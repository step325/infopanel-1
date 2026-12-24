//! The folders of the program. The rules of Windows are exercised with made up
//! variables; the data folders are those of the original, `FileUtil.cs:15-27`.

#![allow(clippy::unwrap_used)]

use std::ffi::OsString;
use std::path::Path;

use ip_platform::{AppFolders, PlatformError};
use ip_store::Platform;

const WINDOWS: [(&str, &str); 2] = [("LOCALAPPDATA", "/local"), ("ProgramData", "/all")];
/// Where the added plugins of an elevated program are: only administrators write there.
const PROTECTED: &str = "/all/infopanel-rs/plugins";

fn variables<'a>(set: &'a [(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    |name| {
        let found = set.iter().find(|(key, _)| *key == name);
        found.map(|(_, value)| OsString::from(value))
    }
}

fn program() -> &'static Path {
    Path::new("/apps/infopanel-rs/infopanel-rs.exe")
}

fn found(platform: Platform, set: &[(&str, &str)]) -> Result<AppFolders, PlatformError> {
    AppFolders::find(platform, variables(set), program())
}

#[test]
fn windows_keeps_the_added_plugins_in_program_data_and_not_in_the_data_folder() {
    let folders = found(Platform::Windows, &WINDOWS).unwrap();
    assert_eq!(folders.data, Path::new("/local/infopanel-rs"));
    assert_eq!(folders.original, Path::new("/local/InfoPanel"));
    assert_eq!(folders.logs, Path::new("/local/infopanel-rs/logs"));
    assert_eq!(folders.plugins, Path::new(PROTECTED));
    assert_eq!(folders.program, Path::new("/apps/infopanel-rs"));
}

/// Never the data folder in its place: a user can write there.
#[test]
fn windows_without_program_data_has_no_folders() {
    for set in [vec![], vec![("ProgramData", "relative")]] {
        let mut all = vec![("LOCALAPPDATA", "/local")];
        all.extend(set);
        let refused = found(Platform::Windows, &all);
        assert!(
            matches!(refused, Err(PlatformError::NoProgramData)),
            "{refused:?}"
        );
    }
}

/// The program is not elevated there.
#[test]
fn linux_keeps_the_added_plugins_in_its_data_folder() {
    let set = [("HOME", "/home/x"), ("ProgramData", "/all")];
    let folders = found(Platform::Linux, &set).unwrap();
    assert_eq!(folders.data, Path::new("/home/x/.local/share/infopanel-rs"));
    assert_eq!(folders.plugins, folders.data.join("plugins"));
}

#[test]
fn another_data_folder_takes_the_logs_and_never_the_protected_plugins() {
    let elsewhere = Path::new("/elsewhere");
    let folders = found(Platform::Windows, &WINDOWS).unwrap();
    let moved = folders.with_data(elsewhere.to_path_buf());
    assert_eq!(moved.data, elsewhere);
    assert_eq!(moved.logs, Path::new("/elsewhere/logs"));
    assert_eq!(moved.plugins, Path::new(PROTECTED));
    let folders = found(Platform::Linux, &[("HOME", "/home/x")]).unwrap();
    let moved = folders.with_data(elsewhere.to_path_buf());
    assert_eq!(moved.plugins, Path::new("/elsewhere/plugins"));
}

#[test]
fn a_missing_variable_or_an_executable_without_folder_is_an_error() {
    assert!(found(Platform::Windows, &[("ProgramData", "/all")]).is_err());
    let set = [("HOME", "/home/x")];
    assert!(AppFolders::find(Platform::Linux, variables(&set), Path::new("alone")).is_err());
}

#[test]
fn the_folders_of_this_machine_are_found() {
    let folders = AppFolders::from_environment().unwrap();
    assert!(folders.program.is_dir());
    assert_eq!(folders.logs, folders.data.join("logs"));
}
