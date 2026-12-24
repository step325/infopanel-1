//! The folders of the program. The rules of Windows are exercised with made up
//! variables; the places of the original are read from `FileUtil.cs:15-27`.

#![allow(clippy::unwrap_used)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use ip_platform::AppFolders;
use ip_store::Platform;

fn variables<'a>(set: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    |name| {
        let found = set.iter().find(|(key, _)| *key == name);
        found.map(|(_, value)| OsString::from(value))
    }
}

fn program() -> &'static Path {
    Path::new("/apps/infopanel-rs/infopanel-rs.exe")
}

#[test]
fn windows_keeps_its_data_apart_and_reads_the_plugins_of_the_original_in_program_data() {
    let set = [("LOCALAPPDATA", "/local"), ("ProgramData", "/all")];
    let folders = AppFolders::find(Platform::Windows, variables(&set), program()).unwrap();
    assert_eq!(folders.data, Path::new("/local/infopanel-rs"));
    assert_eq!(folders.original, Path::new("/local/InfoPanel"));
    assert_eq!(folders.logs, Path::new("/local/infopanel-rs/logs"));
    assert_eq!(folders.plugins, Path::new("/local/infopanel-rs/plugins"));
    let theirs = PathBuf::from("/all/InfoPanel/plugins");
    assert_eq!(folders.original_plugins, Some(theirs));
    assert_eq!(folders.program, Path::new("/apps/infopanel-rs"));
}

#[test]
fn without_program_data_there_are_no_plugins_of_the_original_to_read() {
    for set in [vec![], vec![("ProgramData", "relative")]] {
        let mut all = vec![("LOCALAPPDATA", "/local")];
        all.extend(set);
        let folders = AppFolders::find(Platform::Windows, variables(&all), program()).unwrap();
        assert_eq!(folders.original_plugins, None);
    }
}

/// The Linux port keeps its plugins inside its data folder, which the first run copies.
#[test]
fn linux_has_no_plugin_folder_of_the_original_outside_its_data() {
    let set = [("HOME", "/home/x"), ("ProgramData", "/all")];
    let folders = AppFolders::find(Platform::Linux, variables(&set), program()).unwrap();
    assert_eq!(folders.data, Path::new("/home/x/.local/share/infopanel-rs"));
    assert_eq!(folders.original_plugins, None);
}

#[test]
fn a_missing_variable_or_an_executable_without_folder_is_an_error() {
    let none = variables(&[]);
    assert!(AppFolders::find(Platform::Windows, none, program()).is_err());
    let set = [("HOME", "/home/x")];
    assert!(AppFolders::find(Platform::Linux, variables(&set), Path::new("alone")).is_err());
}

#[test]
fn the_folders_of_this_machine_are_found() {
    let folders = AppFolders::from_environment().unwrap();
    assert!(folders.program.is_dir());
    assert_eq!(folders.logs, folders.data.join("logs"));
}
