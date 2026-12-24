//! The creation and what it is created with, under Wine, which does not keep the
//! permissions given to a folder: what real Windows leaves on it, and that a user cannot
//! write there, is still to be observed.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;
use std::ptr;

use windows_sys::Win32::Security::{
    ACE_HEADER, ACL, CONTAINER_INHERIT_ACE, GetAce, GetSecurityDescriptorControl,
    GetSecurityDescriptorDacl, GetSecurityDescriptorOwner, OBJECT_INHERIT_ACE, SE_DACL_PROTECTED,
};

use super::super::acl::{grants, owner_text};
use super::{attributes, create, descriptor, restrict};
use crate::protection::folder::FOLDER_SDDL;
use crate::protection::private::{PRIVATE_SDDL, private};
use crate::{Grant, Security, first_unprotected};

const ADMINISTRATORS: &str = "S-1-5-32-544";

struct Removed(PathBuf);

impl Drop for Removed {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_folder_is_created_and_one_that_is_there_is_left_as_it_is() {
    let name = format!("ip-create-{}", std::process::id());
    let base = Removed(std::env::temp_dir().join(name));
    // Not the folders above: one at a time.
    assert!(create(&base.0.join("inner"), FOLDER_SDDL).is_err());
    create(&base.0, FOLDER_SDDL).unwrap();
    assert!(base.0.is_dir());
    fs::write(base.0.join("kept"), "x").unwrap();
    create(&base.0, FOLDER_SDDL).unwrap();
    assert!(base.0.join("kept").is_file());
    // Wine takes the call and keeps nothing of it: only that it is made well.
    restrict(&base.0, PRIVATE_SDDL).unwrap();
    assert!(restrict(&base.0.join("missing"), PRIVATE_SDDL).is_err());
}

/// Each entry goes to the files and to the folders created inside.
///
/// # Safety
/// `list` is a permission list of at least three entries.
unsafe fn assert_inherited(list: *const ACL) {
    for index in 0..3 {
        let mut entry = ptr::null_mut();
        // SAFETY: by the contract above; each entry begins with its header.
        let flags = unsafe {
            assert_ne!(GetAce(list, index, &mut entry), 0);
            u32::from((*entry.cast::<ACE_HEADER>()).AceFlags)
        };
        assert_eq!(flags, OBJECT_INHERIT_ACE | CONTAINER_INHERIT_ACE, "{index}");
    }
}

/// The descriptor in the attributes given to the system, read back as the judgement
/// reads a folder.
#[test]
fn what_a_folder_is_created_with_passes_the_judgement() {
    let held = descriptor(FOLDER_SDDL).unwrap();
    let given = attributes(&held).lpSecurityDescriptor;
    assert!(
        !given.is_null(),
        "the folder would take the permissions from above"
    );
    let (mut owner, mut list) = (ptr::null_mut(), ptr::null_mut::<ACL>());
    let (mut defaulted, mut present, mut control, mut revision) = (0, 0, 0, 0);
    // SAFETY: the descriptor just made, and places for what is asked of it.
    unsafe {
        assert_ne!(
            GetSecurityDescriptorOwner(given, &mut owner, &mut defaulted),
            0
        );
        let done = GetSecurityDescriptorDacl(given, &mut present, &mut list, &mut defaulted);
        assert_ne!(done, 0);
        assert_ne!(
            GetSecurityDescriptorControl(given, &mut control, &mut revision),
            0
        );
    }
    assert_ne!(present, 0);
    assert_ne!(
        control & SE_DACL_PROTECTED,
        0,
        "permissions from above would be added"
    );
    // SAFETY: the owner of the descriptor, which is alive.
    let owner = unsafe { owner_text(owner) }.unwrap();
    // SAFETY: the list of the descriptor, which is alive.
    let granted = unsafe { grants(list) }.unwrap();
    let security = Security {
        owner,
        grants: Some(granted),
    };
    let all = |sid: &str, mask| Grant {
        sid: sid.to_owned(),
        mask,
        inherit_only: false,
    };
    let wanted = [
        all(ADMINISTRATORS, 0x1f_01ff),
        all("S-1-5-18", 0x1f_01ff),
        all("S-1-5-32-545", 0x12_00a9),
    ];
    assert_eq!(security.owner, ADMINISTRATORS);
    assert_eq!(security.grants.as_deref(), Some(&wanted[..]));
    // SAFETY: the list of the descriptor, which is alive, with its three entries.
    unsafe { assert_inherited(list) };
    // As the program, as its folder and as a folder above.
    let found = first_unprotected(&base_file(), |_| Some(security.clone()));
    assert_eq!(found, None);
}

fn base_file() -> PathBuf {
    PathBuf::from(r"C:\ProgramData\infopanel-rs\plugins\a.dll")
}

/// The descriptor of the folder of the hosts, read back: owned by the administrators,
/// nothing from above, and nobody but them and the system.
#[test]
fn what_a_private_folder_is_given_grants_administrators_and_system_alone() {
    let held = descriptor(PRIVATE_SDDL).unwrap();
    let (mut owner, mut list) = (ptr::null_mut(), ptr::null_mut::<ACL>());
    let (mut defaulted, mut present, mut control, mut revision) = (0, 0, 0, 0);
    // SAFETY: the descriptor just made, and places for what is asked of it.
    unsafe {
        assert_ne!(
            GetSecurityDescriptorOwner(held.0, &mut owner, &mut defaulted),
            0
        );
        let done = GetSecurityDescriptorDacl(held.0, &mut present, &mut list, &mut defaulted);
        assert_ne!(done, 0);
        assert_ne!(
            GetSecurityDescriptorControl(held.0, &mut control, &mut revision),
            0
        );
    }
    assert_ne!(control & SE_DACL_PROTECTED, 0);
    // SAFETY: the owner and the list of the descriptor, which is alive.
    let (owner, granted) = unsafe { (owner_text(owner).unwrap(), grants(list).unwrap()) };
    let sids: Vec<&str> = granted.iter().map(|grant| grant.sid.as_str()).collect();
    assert_eq!(sids, [ADMINISTRATORS, "S-1-5-18"]);
    assert!(granted.iter().all(|grant| grant.mask == 0x1f_01ff));
    assert_eq!(owner, ADMINISTRATORS);
    let grants = Some(granted);
    assert!(private(&Security { owner, grants }));
}
