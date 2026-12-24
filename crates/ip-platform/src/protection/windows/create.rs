//! A folder created with its own permissions, and those of a private one given again.

use std::ffi::c_void;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

use windows_sys::Win32::Foundation::ERROR_ALREADY_EXISTS;
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1, SE_FILE_OBJECT,
    SetNamedSecurityInfoW,
};
use windows_sys::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, GetSecurityDescriptorDacl, GetSecurityDescriptorOwner,
    OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION, SECURITY_ATTRIBUTES,
};
use windows_sys::Win32::Storage::FileSystem::CreateDirectoryW;

use super::Local;

#[cfg(test)]
mod tests;

/// The security descriptor that `sddl` describes, freed when dropped.
pub(super) fn descriptor(sddl: &str) -> io::Result<Local> {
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

/// What the system is given to create something: the descriptor in `held`, which it must not outlive.
pub(super) fn attributes(held: &Local) -> SECURITY_ATTRIBUTES {
    SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: held.0,
        bInheritHandle: 0,
    }
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

/// Creates `path`, inside a folder that is there, with the permissions of `sddl`. One
/// that exists keeps its own.
pub(in crate::protection) fn create(path: &Path, sddl: &str) -> io::Result<()> {
    create_new(path, sddl).map(|_| ())
}

/// As [`create`], telling whether it is this call that made the folder: it has its
/// permissions from the start.
pub(in crate::protection) fn create_new(path: &Path, sddl: &str) -> io::Result<bool> {
    let held = descriptor(sddl)?;
    let attributes = attributes(&held);
    let name = wide(path);
    // SAFETY: a NUL terminated name, and attributes whose descriptor is alive in `held`.
    if unsafe { CreateDirectoryW(name.as_ptr(), &attributes) } != 0 {
        return Ok(true);
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_ALREADY_EXISTS.cast_signed()) {
        return Ok(false);
    }
    Err(error)
}

/// Gives the folder `path` the owner and the permission list of `sddl`, with nothing
/// inherited from above; what is inside inherits the list.
pub(in crate::protection) fn restrict(path: &Path, sddl: &str) -> io::Result<()> {
    let held = descriptor(sddl)?;
    let (mut owner, mut list) = (ptr::null_mut(), ptr::null_mut::<ACL>());
    let (mut defaulted, mut present) = (0, 0);
    // SAFETY: the descriptor just made, and places for what is asked of it; `owner` and
    // `list` point into it.
    let read = unsafe {
        GetSecurityDescriptorOwner(held.0, &mut owner, &mut defaulted) != 0
            && GetSecurityDescriptorDacl(held.0, &mut present, &mut list, &mut defaulted) != 0
    };
    if !read || present == 0 || list.is_null() {
        return Err(io::Error::other("a description with no permission list"));
    }
    let name = wide(path);
    let asked = OWNER_SECURITY_INFORMATION
        | DACL_SECURITY_INFORMATION
        | PROTECTED_DACL_SECURITY_INFORMATION;
    // SAFETY: a NUL terminated name, and an owner and a list alive in `held`.
    let code = unsafe {
        SetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            asked,
            owner,
            ptr::null_mut(),
            list,
            ptr::null(),
        )
    };
    if code != 0 {
        return Err(io::Error::from_raw_os_error(code.cast_signed()));
    }
    Ok(())
}
