//! The named mappings of the host on Windows: opened read only, never created
//! (`ProxyPluginImage.cs:43-50`).

use std::io;
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{Ordering, fence};

use windows_sys::Win32::Foundation::CloseHandle;
use windows_sys::Win32::System::Memory::{
    FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile,
};

use super::{ImageMemory, ImageOpener};

/// The shared memories of this session.
#[derive(Debug, Clone, Copy, Default)]
pub struct WindowsImageOpener;

impl ImageOpener for WindowsImageOpener {
    fn open(&self, name: &str, size: usize) -> io::Result<Arc<dyn ImageMemory>> {
        Ok(Arc::new(View::open(name, size)?))
    }
}

/// A read only view of the first `size` bytes of a mapping.
struct View {
    address: MEMORY_MAPPED_VIEW_ADDRESS,
    size: usize,
}

// SAFETY: the view belongs to the process, not to a thread; it is only read, and it is
// unmapped once, when the last owner drops it.
unsafe impl Send for View {}
// SAFETY: as above; reading from several threads at once changes nothing.
unsafe impl Sync for View {}

impl View {
    fn open(name: &str, size: usize) -> io::Result<Self> {
        // A zero inside would open another name.
        if name.contains('\0') || size < size_of::<u32>() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let wide: Vec<u16> = name.encode_utf16().chain([0]).collect();
        // SAFETY: `wide` is NUL terminated and outlives the call.
        let mapping = unsafe { OpenFileMappingW(FILE_MAP_READ, 0, wide.as_ptr()) };
        if mapping.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `mapping` is the handle just opened. It fails, rather than giving a
        // shorter view, when the object is smaller than `size`.
        let address = unsafe { MapViewOfFile(mapping, FILE_MAP_READ, 0, 0, size) };
        let mapped = if address.Value.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self { address, size })
        };
        // SAFETY: the handle is closed once; a view keeps the object alive by itself.
        unsafe { CloseHandle(mapping) };
        mapped
    }

    fn start(&self) -> *const u8 {
        self.address.Value.cast()
    }
}

impl ImageMemory for View {
    fn size(&self) -> usize {
        self.size
    }

    fn active_index(&self) -> u32 {
        // SAFETY: the view is mapped, page aligned and at least four bytes long (`open`).
        // Volatile, because the host writes it meanwhile with `Interlocked.Exchange`.
        let index = unsafe { ptr::read_volatile(self.start().cast::<u32>()) };
        fence(Ordering::Acquire);
        index
    }

    fn read(&self, offset: usize, into: &mut [u8]) -> bool {
        let end = offset.checked_add(into.len());
        if end.is_none_or(|end| end > self.size) {
            return false;
        }
        // SAFETY: `offset + into.len()` is inside the mapped view, and `into` is memory of
        // this process apart from it. The host may write meanwhile: the bytes are pixels
        // and integers, and the caller looks at the index again to discard a torn copy.
        unsafe {
            ptr::copy_nonoverlapping(self.start().add(offset), into.as_mut_ptr(), into.len())
        };
        true
    }
}

impl Drop for View {
    fn drop(&mut self) {
        // SAFETY: `address` came from MapViewOfFile and is unmapped only here.
        unsafe { UnmapViewOfFile(self.address) };
    }
}
