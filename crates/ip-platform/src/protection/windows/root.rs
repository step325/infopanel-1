//! The identity of a folder, and the mark of the one we made, in the registry of the
//! machine, which only administrators write.

use std::ffi::c_void;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::{AsRawHandle, RawHandle};
use std::path::Path;
use std::ptr;
use std::time::Duration;

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_ID_INFO, FILE_READ_ATTRIBUTES, FileIdInfo, GetFileInformationByHandle,
    GetFileInformationByHandleEx,
};
use windows_sys::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, REG_SZ, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6464KEY, RegGetValueW, RegSetKeyValueW,
};

use super::create::create_new;
use super::lock::Locked;
use crate::protection::SharedSystem;
use crate::protection::folder::FOLDER_SDDL;

#[cfg(test)]
mod tests;

/// How long another program that settles the folder is waited for: it takes moments, and
/// one that keeps the lock longer is not one of ours.
const WAIT: Duration = Duration::from_secs(30);
/// The value that holds the identity.
const VALUE: &str = "SharedFolder";
/// Room for the identity as text, and for its NUL.
const ROOM: usize = 64;

/// The system with the mark under `subkey` of `HKEY_LOCAL_MACHINE`.
pub(in crate::protection) struct Marked {
    subkey: &'static str,
}

impl Marked {
    /// That of this program.
    pub(in crate::protection) const MACHINE: Self = Self {
        subkey: r"SOFTWARE\infopanel-rs",
    };
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The volume and the file of an open folder.
fn identity_of(handle: RawHandle) -> io::Result<String> {
    // SAFETY: a plain structure of numbers, for which zero is valid.
    let mut info: FILE_ID_INFO = unsafe { std::mem::zeroed() };
    let length = size_of::<FILE_ID_INFO>() as u32;
    let into: *mut c_void = (&raw mut info).cast();
    // SAFETY: an open handle, and the structure of this class with its size.
    if unsafe { GetFileInformationByHandleEx(handle, FileIdInfo, into, length) } != 0 {
        let id = u128::from_le_bytes(info.FileId.Identifier);
        return Ok(format!("{:016x}-{id:032x}", info.VolumeSerialNumber));
    }
    // Where the system has not the long identifier.
    // SAFETY: a plain structure of numbers, for which zero is valid.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: an open handle, and a place for the structure.
    if unsafe { GetFileInformationByHandle(handle, &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let (volume, high, low) = (
        info.dwVolumeSerialNumber,
        info.nFileIndexHigh,
        info.nFileIndexLow,
    );
    Ok(format!("{volume:08x}-{high:08x}{low:08x}"))
}

impl SharedSystem for Marked {
    type Held = Locked;

    fn lock(&self) -> io::Result<Locked> {
        // One mutex for each mark: that of the tests is not that of the program.
        let name = format!(r"Global\{}-settle", self.subkey.replace('\\', "-"));
        Locked::take(&name, WAIT)
    }

    fn identity(&self, path: &Path) -> io::Result<Option<String>> {
        let opened = OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path);
        match opened {
            Ok(folder) => identity_of(folder.as_raw_handle()).map(Some),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn create_new(&self, path: &Path) -> io::Result<bool> {
        create_new(path, FOLDER_SDDL)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }

    fn mark(&self) -> io::Result<Option<String>> {
        let (subkey, value) = (wide(self.subkey), wide(VALUE));
        let mut room = [0_u16; ROOM];
        let mut length = size_of_val(&room) as u32;
        // SAFETY: NUL terminated names, and `room` of `length` bytes.
        let code = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                subkey.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ | RRF_SUBKEY_WOW6464KEY,
                ptr::null_mut(),
                room.as_mut_ptr().cast(),
                &mut length,
            )
        };
        match code {
            ERROR_SUCCESS => {
                let text = room.split(|&unit| unit == 0).next().unwrap_or_default();
                Ok(Some(String::from_utf16_lossy(text)))
            }
            ERROR_FILE_NOT_FOUND => Ok(None),
            code => Err(io::Error::from_raw_os_error(code.cast_signed())),
        }
    }

    fn set_mark(&self, identity: &str) -> io::Result<()> {
        let (subkey, value) = (wide(self.subkey), wide(VALUE));
        let data = wide(identity);
        let length = size_of_val(data.as_slice()) as u32;
        // SAFETY: NUL terminated names, and `length` bytes of data.
        let code = unsafe {
            RegSetKeyValueW(
                HKEY_LOCAL_MACHINE,
                subkey.as_ptr(),
                value.as_ptr(),
                REG_SZ,
                data.as_ptr().cast(),
                length,
            )
        };
        match code {
            ERROR_SUCCESS => Ok(()),
            code => Err(io::Error::from_raw_os_error(code.cast_signed())),
        }
    }
}
