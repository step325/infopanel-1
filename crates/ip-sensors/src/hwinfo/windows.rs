//! The HWiNFO memory on Windows: opened read only, never created.

use std::{env, ptr};

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_FILE_NOT_FOUND, GetLastError};
use windows_sys::Win32::Globalization::GetACP;
use windows_sys::Win32::System::Memory::{
    FILE_MAP_READ, MEMORY_BASIC_INFORMATION, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
    OpenFileMappingW, UnmapViewOfFile, VirtualQuery,
};

use super::{Memory, MemorySource, OpenError};
use crate::HwInfoKey;

const SHARED_MEMORY: &str = "Global\\HWiNFO_SENS_SM2";

/// The HWiNFO memories of this PC.
#[derive(Debug, Clone)]
pub struct WindowsSource {
    name: String,
}

impl WindowsSource {
    /// The memories HWiNFO publishes.
    pub fn new() -> Self {
        Self::with_name(SHARED_MEMORY)
    }

    /// The same, under another name for the local memory; the remote ones are
    /// `{name}_REMOTE_{n}`. Lets a test play HWiNFO.
    pub fn with_name(name: &str) -> Self {
        Self {
            name: name.to_owned(),
        }
    }

    fn wide_name(&self, remote: i32) -> Vec<u16> {
        let name = match remote {
            HwInfoKey::LOCAL => self.name.clone(),
            n => format!("{}_REMOTE_{n}", self.name),
        };
        name.encode_utf16().chain([0]).collect()
    }
}

impl Default for WindowsSource {
    fn default() -> Self {
        Self::new()
    }
}

impl MemorySource for WindowsSource {
    type Memory = WindowsMemory;

    fn open(&mut self, remote: i32) -> Result<WindowsMemory, OpenError> {
        WindowsMemory::open(&self.wide_name(remote))
    }

    fn code_page_number(&self) -> u32 {
        // SAFETY: GetACP takes nothing and only returns a number.
        unsafe { GetACP() }
    }

    fn private_names(&self) -> Vec<String> {
        env::var("COMPUTERNAME").into_iter().collect()
    }
}

/// A read only view of a whole shared memory.
pub struct WindowsMemory {
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    len: usize,
}

impl WindowsMemory {
    fn open(name: &[u16]) -> Result<Self, OpenError> {
        // SAFETY: `name` is NUL terminated (see `wide_name`) and outlives the call.
        let mapping = unsafe { OpenFileMappingW(FILE_MAP_READ, 0, name.as_ptr()) };
        if mapping.is_null() {
            return Err(last_error());
        }
        // SAFETY: `mapping` is the handle just opened; 0 bytes means the whole object.
        let view = unsafe { MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, 0) };
        let mapped = if view.Value.is_null() {
            Err(last_error())
        } else {
            Ok(view)
        };
        // SAFETY: the handle is closed once; a view keeps the object alive by itself.
        unsafe { CloseHandle(mapping) };
        let mut memory = Self {
            view: mapped?,
            len: 0,
        };
        memory.len = memory.region_size()?;
        Ok(memory)
    }

    /// Bytes readable from the start of the view: the object rounded up to whole pages.
    fn region_size(&self) -> Result<usize, OpenError> {
        let mut info = MEMORY_BASIC_INFORMATION::default();
        let size = size_of::<MEMORY_BASIC_INFORMATION>();
        // SAFETY: `info` is writable and `size` is its size; the address is only queried.
        let written = unsafe { VirtualQuery(self.view.Value, &raw mut info, size) };
        if written == 0 {
            return Err(last_error());
        }
        Ok(info.RegionSize)
    }
}

impl Memory for WindowsMemory {
    fn copy(&self, len: usize) -> Vec<u8> {
        let len = len.min(self.len);
        let mut bytes = vec![0_u8; len];
        // SAFETY: the view is mapped until `self` is dropped and has at least `len`
        // readable bytes; `bytes` is a separate allocation of `len` bytes. HWiNFO may
        // write meanwhile: the bytes are plain integers and text, and the caller compares
        // the header before and after to discard a copy taken during an update.
        unsafe {
            ptr::copy_nonoverlapping(self.view.Value.cast::<u8>(), bytes.as_mut_ptr(), len);
        }
        bytes
    }
}

impl Drop for WindowsMemory {
    fn drop(&mut self) {
        // SAFETY: `view` came from MapViewOfFile and is unmapped only here.
        unsafe { UnmapViewOfFile(self.view) };
    }
}

fn last_error() -> OpenError {
    // SAFETY: GetLastError only reads the error of the current thread.
    match unsafe { GetLastError() } {
        ERROR_FILE_NOT_FOUND => OpenError::Missing,
        code => OpenError::Failed(code),
    }
}
