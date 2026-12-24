//! The folders of the program. The rules of Windows are exercised with made up
//! variables; the data folders are those of the original, `FileUtil.cs:15-27`.

#![allow(clippy::unwrap_used)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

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
    let moved = folders.with_data(elsewhere.to_path_buf()).unwrap();
    assert_eq!(moved.data, elsewhere);
    assert_eq!(moved.logs, Path::new("/elsewhere/logs"));
    assert_eq!(moved.plugins, Path::new(PROTECTED));
    let folders = found(Platform::Linux, &[("HOME", "/home/x")]).unwrap();
    let moved = folders.with_data(elsewhere.to_path_buf()).unwrap();
    assert_eq!(moved.plugins, Path::new("/elsewhere/plugins"));
    // Where the two come to be in one place, the platform says whose the plugins are.
    let mut folders = found(Platform::Windows, &WINDOWS).unwrap();
    folders.data = PathBuf::from("/all/infopanel-rs");
    let moved = folders.with_data(elsewhere.to_path_buf()).unwrap();
    assert_eq!(moved.plugins, Path::new(PROTECTED));
}

/// The program writes in its data folder and copies the original one into it: it is
/// never the folder of the protected plugins, one inside it or one that holds it. The
/// variables are chosen by the user (`HKCU`), and `--data-dir` by who starts it.
#[test]
fn a_data_folder_that_meets_the_protected_one_is_refused() {
    let meets = |refused: &Result<AppFolders, PlatformError>| {
        matches!(refused, Err(PlatformError::DataAmongPlugins(_)))
    };
    for local in [
        "/all",
        "/ALL",
        "/all/infopanel-rs",
        "/All/Infopanel-RS/plugins/x",
    ] {
        let set = [("LOCALAPPDATA", local), ("ProgramData", "/all")];
        let refused = found(Platform::Windows, &set);
        assert!(meets(&refused), "{local}: {refused:?}");
    }
    let inside = [
        "/all",
        "/all/infopanel-rs",
        "/ALL/infopanel-rs/plugins",
        "/",
    ];
    for data in inside {
        let folders = found(Platform::Windows, &WINDOWS).unwrap();
        let refused = folders.with_data(PathBuf::from(data));
        assert!(meets(&refused), "{data}: {refused:?}");
    }
    // Beside it is not in it.
    for data in ["/all/infopanel-rs2", "/all/other"] {
        let folders = found(Platform::Windows, &WINDOWS).unwrap();
        assert!(folders.with_data(PathBuf::from(data)).is_ok(), "{data}");
    }
    // Where the program is not elevated there is nothing to keep apart.
    let set = [("HOME", "/home/x"), ("ProgramData", "/home")];
    let folders = found(Platform::Linux, &set).unwrap();
    assert!(folders.with_data(PathBuf::from("/home")).is_ok());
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
