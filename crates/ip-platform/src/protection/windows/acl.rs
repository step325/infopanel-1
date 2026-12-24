//! The owner and the permission list of a file or a folder. Every length is checked
//! before what it covers is read, and what is not understood is refused.

use std::ffi::c_void;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, GetNamedSecurityInfoW, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    ACE_HEADER, ACL, DACL_SECURITY_INFORMATION, GetAce, INHERIT_ONLY_ACE, IsValidAcl, IsValidSid,
    OWNER_SECURITY_INFORMATION, PSID,
};
use windows_sys::Win32::System::SystemServices::{
    ACCESS_ALLOWED_ACE_TYPE, ACCESS_ALLOWED_CALLBACK_ACE_TYPE, ACCESS_DENIED_ACE_TYPE,
    ACCESS_DENIED_CALLBACK_ACE_TYPE, ACCESS_DENIED_CALLBACK_OBJECT_ACE_TYPE,
    ACCESS_DENIED_OBJECT_ACE_TYPE,
};

use super::{Local, units};
use crate::{Grant, Security};

/// The header and the mask, which come before the identifier of an allowing entry.
const BEFORE_SID: usize = size_of::<ACE_HEADER>() + size_of::<u32>();
/// An identifier with no sub authority: revision, count and authority.
const SMALLEST_SID: usize = 8;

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
    Ok(String::from_utf16_lossy(unsafe { units(written) }))
}

/// The owner as text; with no owner there is nothing to trust.
///
/// # Safety
/// `owner` is null or points to a valid identifier.
pub(super) unsafe fn owner_text(owner: PSID) -> io::Result<String> {
    if owner.is_null() {
        return Err(io::Error::other("no owner"));
    }
    // SAFETY: by the contract above.
    unsafe { text(owner) }
}

/// What the entry grants; a denial gives `None`.
///
/// # Safety
/// `entry` points to an entry of a permission list, aligned to four bytes, all of whose
/// `AceSize` bytes can be read.
pub(super) unsafe fn translate(entry: *const c_void) -> io::Result<Option<Grant>> {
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
    let size = usize::from(header.AceSize);
    let short = || io::Error::other("an entry too short for its identifier");
    if size < BEFORE_SID + SMALLEST_SID {
        return Err(short());
    }
    let bytes = entry.cast::<u8>();
    // SAFETY: the entry holds at least `BEFORE_SID + SMALLEST_SID` bytes, the mask after
    // the header and the identifier after the mask.
    let (mask, sid, parts) = unsafe {
        let sid = bytes.add(BEFORE_SID);
        let mask = bytes.add(size_of::<ACE_HEADER>()).cast::<u32>();
        (mask.read_unaligned(), sid, usize::from(*sid.add(1)))
    };
    if BEFORE_SID + SMALLEST_SID + size_of::<u32>() * parts > size {
        return Err(short());
    }
    let sid: PSID = sid.cast_mut().cast();
    // SAFETY: the identifier and all its sub authorities are within the entry.
    if unsafe { IsValidSid(sid) } == 0 {
        return Err(io::Error::other("an identifier that is not valid"));
    }
    Ok(Some(Grant {
        // SAFETY: just checked.
        sid: unsafe { text(sid) }?,
        mask,
        inherit_only: u32::from(header.AceFlags) & INHERIT_ONLY_ACE != 0,
    }))
}

/// The granting entries of a list.
///
/// # Safety
/// `list` points to a permission list, aligned, all of whose `AclSize` bytes can be read.
pub(super) unsafe fn grants(list: *const ACL) -> io::Result<Vec<Grant>> {
    // SAFETY: by the contract above; it checks that the entries are within the list.
    if unsafe { IsValidAcl(list) } == 0 {
        return Err(io::Error::other("a permission list that is not valid"));
    }
    // SAFETY: a valid list.
    let count = u32::from(unsafe { (*list).AceCount });
    let entry = |index| {
        let mut entry = ptr::null_mut();
        // SAFETY: a valid list; `entry` receives a pointer into it.
        if unsafe { GetAce(list, index, &mut entry) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: an entry of a valid list, which holds its `AceSize` bytes.
        unsafe { translate(entry) }
    };
    (0..count).filter_map(|at| entry(at).transpose()).collect()
}

/// What the list grants. With no list at all, which grants everything to everyone,
/// `None`: not to be taken for an empty list, which grants nothing.
///
/// # Safety
/// `list` is null or as [`grants`] wants it.
pub(super) unsafe fn listed(list: *const ACL) -> io::Result<Option<Vec<Grant>>> {
    if list.is_null() {
        return Ok(None);
    }
    // SAFETY: not null, so by the contract above a list.
    unsafe { grants(list) }.map(Some)
}

/// The owner and the granting entries that Windows has for `path`.
pub(super) fn query(path: &Path) -> io::Result<Security> {
    let name: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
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
    // SAFETY: the owner in the descriptor, or null.
    let owner = unsafe { owner_text(owner) }?;
    // SAFETY: the list in the descriptor, alive while `_owned` is, or null.
    let grants = unsafe { listed(list) }?;
    Ok(Security { owner, grants })
}
