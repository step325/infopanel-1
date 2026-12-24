//! The folders of the program. The rules of Windows are exercised with made up
//! variables; the data folders are those of the original, `FileUtil.cs:15-27`.

#![allow(clippy::unwrap_used)]

mod fake_folders;

use std::path::Path;

use fake_folders::{USER_SID, WINDOWS, found, found_at, program, system, variables};
use ip_platform::{AppFolders, PlatformError};
use ip_store::Platform;

/// Where the added plugins of an elevated program are: only administrators write there.
const PROTECTED: &str = "/all/infopanel-rs/plugins";

/// Where its plugin hosts write: beside the plugins, a folder for each user.
const HOSTS: &str = "/all/infopanel-rs/hosts/S-1-5-21-1-2-3-1001";

#[test]
fn windows_keeps_the_added_plugins_in_program_data_and_not_in_the_data_folder() {
    let folders = found(Platform::Windows, &WINDOWS).unwrap();
    assert_eq!(folders.data, Path::new("/local/infopanel-rs"));
    assert_eq!(folders.original, Path::new("/local/InfoPanel"));
    assert_eq!(folders.logs, Path::new("/local/infopanel-rs/logs"));
    assert_eq!(folders.plugins, Path::new(PROTECTED));
    assert_eq!(folders.host_data, Path::new(HOSTS));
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
    assert_eq!(folders.host_data, folders.data);
}

#[test]
fn another_data_folder_takes_the_logs_and_never_the_protected_plugins() {
    let elsewhere = Path::new("/elsewhere");
    let moved = found_at(Platform::Windows, &WINDOWS, elsewhere).unwrap();
    assert_eq!(moved.data, elsewhere);
    assert_eq!(moved.logs, Path::new("/elsewhere/logs"));
    assert_eq!(moved.plugins, Path::new(PROTECTED));
    assert_eq!(moved.host_data, Path::new(HOSTS));
    let moved = found_at(Platform::Linux, &[("HOME", "/home/x")], elsewhere).unwrap();
    assert_eq!(moved.plugins, Path::new("/elsewhere/plugins"));
    assert_eq!(moved.host_data, elsewhere);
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
        let refused = found_at(Platform::Windows, &WINDOWS, data);
        assert!(meets(&refused), "{data}: {refused:?}");
    }
    // Beside it is not in it.
    for data in ["/all/infopanel-rs2", "/all/other"] {
        let found = found_at(Platform::Windows, &WINDOWS, data);
        assert!(found.is_ok(), "{data}: {found:?}");
    }
    // The folder asked for is the one judged: it is the way out of a bad `Local AppData`.
    let set = [("LOCALAPPDATA", "/all"), ("ProgramData", "/all")];
    let moved = found_at(Platform::Windows, &set, "/elsewhere").unwrap();
    assert_eq!(moved.data, Path::new("/elsewhere"));
    // Where the program is not elevated there is nothing to keep apart.
    let set = [("HOME", "/home/x"), ("ProgramData", "/home")];
    assert!(found_at(Platform::Linux, &set, "/home").is_ok());
}

/// Another name of the same folder, as a junction or a short name of Windows: what is
/// compared is also where each path leads. Seen with a symbolic link; that Windows leads
/// a junction and `PROGRA~3` there is to be observed on it.
#[cfg(unix)]
#[test]
fn a_data_folder_that_a_link_leads_to_the_protected_one_is_refused() {
    use std::{fs, os::unix::fs::symlink};

    let name = format!("folders-link-{}", std::process::id());
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let (all, link) = (scratch.join("all"), scratch.join("link"));
    fs::create_dir_all(&all).unwrap();
    symlink(&all, &link).unwrap();
    let text = |path: &Path| path.to_str().unwrap().to_owned();
    let (all, link) = (text(&all), text(&link));
    // A link that leads nowhere: what it will lead to once made cannot be told.
    let dangling = scratch.join("dangling");
    symlink(format!("{all}/infopanel-rs"), &dangling).unwrap();
    let set = [("LOCALAPPDATA", "/local"), ("ProgramData", all.as_str())];
    for data in [dangling.clone(), dangling.join("x")] {
        let found = found_at(Platform::Windows, &set, data);
        let unclear = matches!(found, Err(PlatformError::UnclearDataFolder(_)));
        assert!(unclear, "{found:?}");
    }
    let mut refused = Vec::new();
    // The protected folder is not there yet, and then it is.
    for _ in 0..2 {
        let set = [("LOCALAPPDATA", link.as_str()), ("ProgramData", &all)];
        refused.push(found(Platform::Windows, &set));
        let set = [("LOCALAPPDATA", "/local"), ("ProgramData", all.as_str())];
        for data in [link.clone(), format!("{link}/infopanel-rs/plugins/x")] {
            refused.push(found_at(Platform::Windows, &set, data));
        }
        // The other way round: it is `ProgramData` that is told through the link.
        let set = [("LOCALAPPDATA", all.as_str()), ("ProgramData", &link)];
        refused.push(found(Platform::Windows, &set));
        fs::create_dir_all(format!("{all}/infopanel-rs/plugins")).unwrap();
    }
    fs::remove_dir_all(&scratch).unwrap();
    for found in refused {
        let meets = matches!(found, Err(PlatformError::DataAmongPlugins(_)));
        assert!(meets, "{found:?}");
    }
}

#[test]
fn a_missing_variable_or_an_executable_without_folder_is_an_error() {
    assert!(found(Platform::Windows, &[("ProgramData", "/all")]).is_err());
    let set = [("HOME", "/home/x")];
    let alone = Path::new("alone");
    assert!(AppFolders::find(Platform::Linux, variables(&set), alone, None, &system()).is_err());
}

#[test]
fn the_folders_of_this_machine_are_found() {
    let folders = AppFolders::from_environment(None).unwrap();
    assert!(folders.program.is_dir());
    assert_eq!(folders.logs, folders.data.join("logs"));
    // The folder of the hosts of the user that runs this.
    #[cfg(windows)]
    {
        let user = folders.host_data.file_name().unwrap().to_string_lossy();
        assert!(user.starts_with("S-1-5-"), "{user}");
    }
}

/// The identifier of the user is part of a path: without it, or with what is not one,
/// there are no folders.
#[test]
fn windows_without_the_identifier_of_the_user_has_no_folders() {
    assert!(USER_SID.starts_with("S-1-"));
    for user in [
        None,
        Some(""),
        Some("S-1-5-21\\.."),
        Some("S-1-../x"),
        Some("admin"),
    ] {
        let mut told = system();
        told.user = user.map(str::to_owned);
        let set = variables(&WINDOWS);
        let found = AppFolders::find(Platform::Windows, set, program(), None, &told);
        let unknown = matches!(found, Err(PlatformError::NoUserIdentifier));
        assert!(unknown, "{user:?}: {found:?}");
    }
}
