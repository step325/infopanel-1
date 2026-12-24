//! The owner and the permission list of a file or a folder, and the judgement of the
//! place a program runs from. What cannot be read or understood is refused.

use std::ffi::c_void;
use std::fs;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::ptr;

use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, GetNamedSecurityInfoW, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, DACL_SECURITY_INFORMATION, GetAce, INHERIT_ONLY_ACE,
    OWNER_SECURITY_INFORMATION, PSID,
};
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
use windows_sys::Win32::System::SystemServices::{
    ACCESS_ALLOWED_ACE_TYPE, ACCESS_ALLOWED_CALLBACK_ACE_TYPE, ACCESS_DENIED_ACE_TYPE,
    ACCESS_DENIED_CALLBACK_ACE_TYPE, ACCESS_DENIED_CALLBACK_OBJECT_ACE_TYPE,
    ACCESS_DENIED_OBJECT_ACE_TYPE,
};
use windows_sys::Win32::System::WindowsProgramming::DRIVE_FIXED;

use super::{Grant, Security, first_unprotected, local_path};
use crate::PlatformError;
use crate::error::system;

/// Memory that the system allocated for us.
struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: allocated by the system with `LocalAlloc`, freed once; null is ignored.
        unsafe { LocalFree(self.0) };
    }
}

/// # Safety
/// `sid` is null or points to a valid identifier.
unsafe fn text(sid: PSID) -> io::Result<String> {
    let mut written = ptr::null_mut();
    // SAFETY: by the contract above; `written` receives a new string.
    if unsafe { ConvertSidToStringSidW(sid, &mut written) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let _owned = Local(written.cast());
    // SAFETY: a NUL terminated string, alive while `_owned` is.
    let length = (0..).take_while(|&at| unsafe { *written.add(at) } != 0);
    // SAFETY: `length` units were just read.
    let units = unsafe { std::slice::from_raw_parts(written, length.count()) };
    Ok(String::from_utf16_lossy(units))
}

/// The entry `index` of the list, if it grants; denials give `None`.
///
/// # Safety
/// `list` points to a valid permission list.
unsafe fn grant(list: *const ACL, index: u32) -> io::Result<Option<Grant>> {
    let mut entry = ptr::null_mut();
    // SAFETY: by the contract above; `entry` receives a pointer into the list.
    if unsafe { GetAce(list, index, &mut entry) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: every entry begins with a header.
    let header = unsafe { *entry.cast::<ACE_HEADER>() };
    match u32::from(header.AceType) {
        ACCESS_ALLOWED_ACE_TYPE | ACCESS_ALLOWED_CALLBACK_ACE_TYPE => {}
        ACCESS_DENIED_ACE_TYPE
        | ACCESS_DENIED_CALLBACK_ACE_TYPE
        | ACCESS_DENIED_OBJECT_ACE_TYPE
        | ACCESS_DENIED_CALLBACK_OBJECT_ACE_TYPE => return Ok(None),
        _ => return Err(io::Error::other("an entry of a kind that is not known")),
    }
    let allowed = entry.cast::<ACCESS_ALLOWED_ACE>();
    // SAFETY: entries of these two kinds have this layout, with the identifier in place
    // of `SidStart`.
    let (mask, sid) = unsafe { ((*allowed).Mask, &raw mut (*allowed).SidStart) };
    Ok(Some(Grant {
        // SAFETY: the identifier of the entry, alive with the list.
        sid: unsafe { text(sid.cast()) }?,
        mask,
        inherit_only: u32::from(header.AceFlags) & INHERIT_ONLY_ACE != 0,
    }))
}

fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

fn query(path: &Path) -> io::Result<Security> {
    let name = wide(path);
    let (mut owner, mut list) = (ptr::null_mut(), ptr::null_mut::<ACL>());
    let mut descriptor = ptr::null_mut();
    // SAFETY: a NUL terminated name, and places for what is asked; `owner` and `list`
    // point into `descriptor`.
    let code = unsafe {
        GetNamedSecurityInfoW(
            name.as_ptr(),
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &mut owner,
            ptr::null_mut(),
            &mut list,
            ptr::null_mut(),
            &mut descriptor,
        )
    };
    if code != 0 {
        return Err(io::Error::from_raw_os_error(code.cast_signed()));
    }
    let _owned = Local(descriptor);
    // SAFETY: the owner in the descriptor, or null, which is refused.
    let owner = unsafe { text(owner) }?;
    let grants = match list.is_null() {
        true => None,
        false => {
            // SAFETY: a list of the descriptor, alive while `_owned` is.
            let count = u32::from(unsafe { (*list).AceCount });
            // SAFETY: as above.
            let entries = (0..count).filter_map(|at| unsafe { grant(list, at) }.transpose());
            Some(entries.collect::<io::Result<_>>()?)
        }
    };
    Ok(Security { owner, grants })
}

pub(super) fn read(path: &Path) -> Result<Security, PlatformError> {
    query(path).map_err(system("read the permissions"))
}

/// Whether `path`, of the form `C:\...`, is on a disk fixed in this computer.
fn on_fixed_drive(path: &Path) -> bool {
    let root: Vec<u16> = path.as_os_str().encode_wide().take(3).chain([0]).collect();
    // SAFETY: a NUL terminated root.
    unsafe { GetDriveTypeW(root.as_ptr()) == DRIVE_FIXED }
}

pub(super) fn check(program: &Path) -> Result<PathBuf, PlatformError> {
    let refused = |path: &Path| PlatformError::UnprotectedProgram(path.to_path_buf());
    // Links and junctions are followed: what is judged is what will be run.
    let resolved = fs::canonicalize(program).map_err(|_| refused(program))?;
    let local = resolved.to_str().and_then(local_path);
    let local = local.filter(|path| on_fixed_drive(path));
    let local = local.ok_or_else(|| refused(&resolved))?;
    match first_unprotected(&local, |path| query(path).ok()) {
        Some(path) => Err(refused(&path)),
        None => Ok(local),
    }
}
