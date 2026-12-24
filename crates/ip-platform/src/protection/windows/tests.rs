//! The reading of a permission list, on entries built here, run under Wine. What real
//! Windows answers is still to be observed.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::ffi::c_void;
use std::ptr;

use windows_sys::Win32::Security::Authorization::ConvertStringSidToSidW;
use windows_sys::Win32::Security::{
    ACE_HEADER, ACL, ACL_REVISION, AddAccessAllowedAceEx, AddAccessDeniedAce, GetAce,
    INHERIT_ONLY_ACE, InitializeAcl, PSID,
};

use super::acl::{grants, listed, owner_text, translate};
use crate::Grant;

const USERS: &str = "S-1-5-32-545";

/// A list of one allowing entry for the users, then what `more` adds.
fn list(flags: u32, more: impl FnOnce(*mut ACL, PSID)) -> Vec<u32> {
    let mut buffer = vec![0_u32; 64];
    let acl = buffer.as_mut_ptr().cast::<ACL>();
    let name: Vec<u16> = USERS.encode_utf16().chain([0]).collect();
    let mut sid = ptr::null_mut();
    // SAFETY: a NUL terminated identifier and a place for it; the list has the size
    // given, aligned, and each call gets valid arguments.
    unsafe {
        assert_ne!(ConvertStringSidToSidW(name.as_ptr(), &mut sid), 0);
        assert_ne!(InitializeAcl(acl, 256, ACL_REVISION), 0);
        assert_ne!(AddAccessAllowedAceEx(acl, ACL_REVISION, flags, 0x2, sid), 0);
    }
    more(acl, sid);
    buffer
}

fn read_list(buffer: &[u32]) -> std::io::Result<Vec<Grant>> {
    // SAFETY: a buffer that holds the whole list, aligned and alive.
    unsafe { grants(buffer.as_ptr().cast()) }
}

fn users(mask: u32, inherit_only: bool) -> Grant {
    Grant {
        sid: USERS.to_owned(),
        mask,
        inherit_only,
    }
}

#[test]
fn an_entry_tells_who_what_and_whether_only_for_what_is_inside() {
    let both = list(INHERIT_ONLY_ACE, |acl, sid| {
        // SAFETY: the list has room, and the identifier is valid.
        unsafe {
            assert_ne!(AddAccessAllowedAceEx(acl, ACL_REVISION, 0, 0x40, sid), 0);
            assert_ne!(AddAccessDeniedAce(acl, ACL_REVISION, 0x1, sid), 0);
        }
    });
    let found = read_list(&both).unwrap();
    assert_eq!(found, [users(0x2, true), users(0x40, false)]);
}

/// An allowing entry of a kind with another layout is not skipped: it would be a right
/// that goes unseen.
#[test]
fn an_entry_of_an_unknown_kind_refuses_the_whole_list() {
    // `ACCESS_ALLOWED_OBJECT`, a mandatory label, and a number with no meaning yet.
    for kind in [5, 0x11, 0x7f] {
        let odd = list(0, |acl, _| {
            let mut entry = ptr::null_mut();
            // SAFETY: the list has one entry, whose header is written.
            unsafe {
                assert_ne!(GetAce(acl, 0, &mut entry), 0);
                (*entry.cast::<ACE_HEADER>()).AceType = kind;
            }
        });
        assert!(read_list(&odd).is_err(), "{kind}");
    }
}

#[test]
fn a_list_that_is_not_valid_is_refused() {
    let mut broken = list(0, |_, _| {});
    // The revision is the first byte.
    broken[0] &= !0xff;
    assert!(read_list(&broken).is_err());
}

/// The words of one entry: header (kind, flags, size), mask, and the identifier.
fn of_kind(kind: u32, size: u32, revision: u32, parts: u32) -> std::io::Result<Option<Grant>> {
    let mut words = [0_u32; 32];
    words[0] = size << 16 | kind;
    words[1] = 0x2;
    words[2] = revision | parts << 8;
    words[3] = 0x0500_0000;
    words[4] = 18;
    // SAFETY: an aligned entry, all of whose bytes are in `words`.
    unsafe { translate(words.as_ptr().cast::<c_void>()) }
}

/// An allowing entry.
fn one(size: u32, revision: u32, parts: u32) -> std::io::Result<Option<Grant>> {
    of_kind(0, size, revision, parts)
}

/// `ACCESS_ALLOWED_CALLBACK` (9), with a condition, is laid out as a plain allowing
/// entry and grants as much. The denials of the other shapes (1, 6, 10, 12) grant
/// nothing.
#[test]
fn a_conditional_allowing_entry_grants_and_the_denials_do_not() {
    let granted = of_kind(9, 20, 1, 1).unwrap().unwrap();
    let wanted = Grant {
        sid: "S-1-5-18".to_owned(),
        mask: 0x2,
        inherit_only: false,
    };
    assert_eq!(granted, wanted);
    for kind in [1, 6, 10, 12] {
        assert_eq!(of_kind(kind, 20, 1, 1).unwrap(), None, "{kind}");
    }
}

#[test]
fn an_identifier_must_be_valid_and_fit_in_its_entry() {
    assert_eq!(one(20, 1, 1).unwrap().unwrap().sid, "S-1-5-18");
    // Too short for any identifier, too short for this one, more parts than an
    // identifier has, and a revision that does not exist.
    for (size, revision, parts) in [(12, 1, 0), (16, 1, 1), (100, 1, 16), (20, 2, 1)] {
        let found = one(size, revision, parts);
        assert!(found.is_err(), "{size} {revision} {parts}: {found:?}");
    }
}

/// No list at all grants everything to everyone: it must not read as an empty one, which
/// grants nothing.
#[test]
fn an_absent_list_is_not_an_empty_one() {
    // SAFETY: null is allowed.
    assert_eq!(unsafe { listed(ptr::null()) }.unwrap(), None);
    let one = list(0, |_, _| {});
    // SAFETY: a buffer that holds the whole list, aligned and alive.
    let found = unsafe { listed(one.as_ptr().cast()) }.unwrap();
    assert_eq!(found, Some(vec![users(0x2, false)]));
}

#[test]
fn no_owner_is_refused() {
    // SAFETY: null is allowed.
    assert!(unsafe { owner_text(ptr::null_mut()) }.is_err());
}
