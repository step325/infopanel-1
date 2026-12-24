//! A data folder whose way cannot be told is refused. The nearest tests are those of
//! `folders_place.rs`, where every part of the way can be read. Seen with the permissions
//! of Linux; what Windows denies is to be observed on it.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod fake_folders;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use fake_folders::{WINDOWS, found_at};
use ip_platform::PlatformError;
use ip_store::Platform;

#[test]
fn a_data_folder_behind_a_folder_that_cannot_be_read_is_refused() {
    let name = format!("folders-unclear-{}", std::process::id());
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let locked = scratch.join("locked");
    fs::create_dir_all(locked.join("data")).unwrap();
    let mode = |mode| fs::set_permissions(&locked, PermissionsExt::from_mode(mode));
    let readable = found_at(Platform::Windows, &WINDOWS, locked.join("data"));
    mode(0o000).unwrap();
    // Whether something is there, and where it leads, is not told.
    let found = found_at(Platform::Windows, &WINDOWS, locked.join("data"));
    mode(0o755).unwrap();
    fs::remove_dir_all(&scratch).unwrap();
    assert!(readable.is_ok(), "{readable:?}");
    let unclear = matches!(found, Err(PlatformError::UnclearDataFolder(_)));
    assert!(unclear, "{found:?}");
}
