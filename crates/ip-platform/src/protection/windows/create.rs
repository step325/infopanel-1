//! A folder created with its own permissions, those of `FOLDER_SDDL`.

use std::ffi::c_void;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

use windows_sys::Win32::Foundation::ERROR_ALREADY_EXISTS;
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
use windows_sys::Win32::Storage::FileSystem::CreateDirectoryW;

use super::Local;
use crate::protection::folder::FOLDER_SDDL;

#[cfg(test)]
mod tests;

/// The security descriptor that `sddl` describes, freed when dropped.
fn descriptor(sddl: &str) -> io::Result<Local> {
    let text: Vec<u16> = sddl.encode_utf16().chain([0]).collect();
    let mut made: *mut c_void = ptr::null_mut();
    // SAFETY: a NUL terminated description and a place for the descriptor; its size is
    // not asked.
    let done = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            text.as_ptr(),
            SDDL_REVISION_1,
            &mut made,
            ptr::null_mut(),
        )
    };
    if done == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(Local(made))
}

/// What `CreateDirectoryW` is given: the descriptor in `held`, which it must not outlive.
fn attributes(held: &Local) -> SECURITY_ATTRIBUTES {
    SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: held.0,
        bInheritHandle: 0,
    }
}

/// Creates `path`, inside a folder that is there. One that exists keeps its permissions.
pub(in crate::protection) fn create(path: &Path) -> io::Result<()> {
    let held = descriptor(FOLDER_SDDL)?;
    let attributes = attributes(&held);
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: a NUL terminated name, and attributes whose descriptor is alive in `held`.
    if unsafe { CreateDirectoryW(name.as_ptr(), &attributes) } != 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_ALREADY_EXISTS.cast_signed()) {
        return Ok(());
    }
    Err(error)
}
