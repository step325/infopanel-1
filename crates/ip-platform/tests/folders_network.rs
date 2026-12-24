//! A data folder that leads to a drive of the network, and where it was judged to lead.
//! The nearest tests are those of `folders_place.rs`, which has no room left and judges
//! by the text and the folders of Windows. The drives are made up: what Windows tells of a
//! mapped letter is to be observed on it.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod fake_folders;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use fake_folders::{WINDOWS, found_at, program, system, variables};
use ip_platform::{AppFolders, PlatformError, SystemFolders};
use ip_store::{Platform, leads_to};

/// The drive of the network of these tests: whatever is under a folder of this name.
fn mapped(path: &Path) -> bool {
    path.components().any(|part| part.as_os_str() == "mapped")
}

fn found(data: PathBuf) -> Result<AppFolders, PlatformError> {
    let system = SystemFolders {
        on_network: Some(mapped),
        ..system()
    };
    let variables = variables(&WINDOWS);
    AppFolders::find(Platform::Windows, variables, program(), Some(data), &system)
}

#[test]
fn a_data_folder_that_leads_to_a_drive_of_the_network_is_refused() {
    let name = format!("folders-network-{}", std::process::id());
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    drop(fs::remove_dir_all(&scratch));
    fs::create_dir_all(scratch.join("mapped")).unwrap();
    fs::create_dir_all(scratch.join("own")).unwrap();
    symlink(scratch.join("mapped"), scratch.join("letter")).unwrap();
    for data in ["mapped/data", "letter/data"] {
        let refused = found(scratch.join(data));
        let unclear = matches!(refused, Err(PlatformError::UnclearDataFolder(_)));
        assert!(unclear, "{data}: {refused:?}");
    }
    let taken = found(scratch.join("own/data"));
    fs::remove_dir_all(&scratch).unwrap();
    assert!(taken.is_ok(), "{taken:?}");
}

#[test]
fn where_the_data_folder_led_is_kept_where_it_was_judged() {
    let judged = found_at(Platform::Windows, &WINDOWS, "/elsewhere/data").unwrap();
    assert_eq!(
        judged.data_leads,
        Some(leads_to(Path::new("/elsewhere/data")))
    );
    let free = found_at(Platform::Linux, &[("HOME", "/home/x")], "/apps").unwrap();
    assert_eq!(free.data_leads, None);
}
