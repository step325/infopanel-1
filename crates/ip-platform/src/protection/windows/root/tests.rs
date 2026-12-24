//! The making and the mark of the shared folder, under Wine, where the user writes the
//! registry of the machine and permissions are not kept: that only administrators can
//! write the mark, and the identity on NTFS, are still to be observed on Windows. There
//! it needs an administrator.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::path::PathBuf;

use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RegDeleteKeyValueW, RegDeleteKeyW};

use super::{Marked, VALUE, wide};
use crate::protection::folder::FOLDER_SDDL;
use crate::protection::windows::{System, create};
use crate::protection::{
    SharedSystem, check_ours, check_protected_tree, ensure_judged, settle_shared,
};

const SUBKEY: &str = r"SOFTWARE\infopanel-rs-test";

struct Removed(PathBuf);

impl Drop for Removed {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
        let subkey = wide(SUBKEY);
        // SAFETY: a NUL terminated name of a key of this test.
        unsafe { RegDeleteKeyW(HKEY_LOCAL_MACHINE, subkey.as_ptr()) };
    }
}

#[test]
fn a_folder_is_made_and_marked_and_one_without_the_mark_is_set_aside() {
    let name = format!("ip-shared-{}", std::process::id());
    let base = Removed(std::env::temp_dir().join(name));
    fs::create_dir_all(&base.0).unwrap();
    let shared = base.0.join("infopanel-rs");
    let marked = Marked { subkey: SUBKEY };
    let (subkey, value) = (wide(SUBKEY), wide(VALUE));
    // SAFETY: NUL terminated names of this test.
    let forget =
        || unsafe { RegDeleteKeyValueW(HKEY_LOCAL_MACHINE, subkey.as_ptr(), value.as_ptr()) };
    forget();
    assert_eq!(marked.mark().unwrap(), None);
    assert_eq!(marked.identity(&shared).unwrap(), None);
    assert_eq!(settle_shared(&shared, &marked).unwrap(), None);
    let identity = marked.identity(&shared).unwrap().unwrap();
    assert_eq!(marked.mark().unwrap(), Some(identity.clone()));
    check_ours(&shared, &marked).unwrap();
    assert_eq!(settle_shared(&shared, &marked).unwrap(), None);
    // Another folder in its place is not ours, though nothing else tells them apart.
    fs::write(shared.join("planted"), "x").unwrap();
    forget();
    let aside = settle_shared(&shared, &marked).unwrap().unwrap();
    assert!(aside.join("planted").is_file());
    assert!(!shared.join("planted").exists());
    assert_ne!(marked.identity(&shared).unwrap().unwrap(), identity);
}

/// Only on real Windows, from a prompt of an administrator, as Wine keeps neither the
/// owner nor the list a folder is created with. It makes and removes a folder of its own
/// under `ProgramData`, with a mark of the test:
/// `cargo test -p ip-platform on_real_windows -- --ignored`
#[test]
#[ignore = "real Windows, as administrator"]
fn on_real_windows_the_folder_of_plugins_is_made_and_passes() {
    let name = format!("infopanel-rs-test-{}", std::process::id());
    let data = PathBuf::from(std::env::var_os("ProgramData").unwrap());
    let own = Removed(data.join(name));
    let plugins = own.0.join("plugins");
    settle_shared(&own.0, &Marked { subkey: SUBKEY }).unwrap();
    let make = |path: &std::path::Path| create(path, FOLDER_SDDL);
    ensure_judged(&plugins, &System, make).unwrap();
    // What is added afterwards takes its permissions from the folder.
    fs::write(plugins.join("a.dll"), "x").unwrap();
    check_protected_tree(&plugins).unwrap();
}
