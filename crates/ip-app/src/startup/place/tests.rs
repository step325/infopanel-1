//! The current folder is that of every thread: it is changed in a process of its own.
//! The nearest test is that of `--data-dir` in `tests/startup.rs`, which moves nowhere.

#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use super::work_in;

/// The folder the other process is to move to; unset, it does nothing.
const FOLDER: &str = "IP_APP_TEST_FOLDER";

#[test]
fn moves_and_keeps_the_paths_already_told() {
    let Some(folder) = std::env::var_os(FOLDER).map(PathBuf::from) else {
        return;
    };
    let before = std::env::current_dir().unwrap();
    let found = crate::startup::folders(Some(Path::new("elsewhere"))).unwrap();
    work_in(&folder).unwrap();
    let now = std::env::current_dir().unwrap().canonicalize().unwrap();
    assert_eq!(now, folder.canonicalize().unwrap());
    assert_eq!(found.data, before.join("elsewhere"));
    assert!(work_in(&folder.join("not-there")).is_err());
}

#[test]
fn the_folder_of_the_program_becomes_the_current_one() {
    let name = "startup::place::tests::moves_and_keeps_the_paths_already_told";
    let done = Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact"])
        .env(FOLDER, Path::new(env!("CARGO_MANIFEST_DIR")).join("tests"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success(), "{said}");
    assert!(said.contains("1 passed"), "{said}");
}
