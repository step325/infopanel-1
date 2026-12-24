//! Where the data folder of an elevated program may be: not where the program or Windows
//! are, and without `--data-dir` in the folder of the user. The folders are made up; that
//! a junction and a short name lead there on Windows is to be observed on it.

#![allow(clippy::unwrap_used)]

mod fake_folders;

use std::path::PathBuf;

use fake_folders::{WINDOWS, found, found_at, program, system, variables};
use ip_platform::{AppFolders, PlatformError, SystemFolders};
use ip_store::Platform;

fn refused_naming<T: std::fmt::Debug>(found: Result<T, PlatformError>, data: &str) -> String {
    let said = found.unwrap_err().to_string();
    assert!(said.contains(data) && said.contains("--data-dir"), "{said}");
    said
}

#[test]
fn a_data_folder_that_is_holds_or_is_inside_the_program_or_windows_is_refused() {
    for (data, kept) in [
        ("/apps/infopanel-rs", "/apps/infopanel-rs"),
        ("/APPS/Infopanel-RS/data", "/apps/infopanel-rs"),
        ("/apps", "/apps/infopanel-rs"),
        ("/disk/Program Files", "/disk/Program Files"),
        ("/disk/program files/x/y", "/disk/Program Files"),
        ("/disk/Programs (x86)/x", "/disk/Programs (x86)"),
        ("/disk/WINDOWS/Temp", "/disk/Windows"),
        ("/disk", "/disk/"),
    ] {
        let found = found_at(Platform::Windows, &WINDOWS, data);
        let among = matches!(found, Err(PlatformError::DataAmongSystem { .. }));
        assert!(among, "{data}: {found:?}");
        let said = refused_naming(found, data);
        assert!(said.contains(kept), "{said}");
    }
    // The same without `--data-dir`, from a variable the user chose.
    let set = [
        ("LOCALAPPDATA", "/disk/Program Files"),
        ("ProgramData", "/all"),
    ];
    let refused = found(Platform::Windows, &set);
    let among = matches!(refused, Err(PlatformError::DataAmongSystem { .. }));
    assert!(among, "{refused:?}");
    // Beside is not inside.
    for data in [
        "/apps/infopanel-rs2",
        "/disk/Program Files2",
        "/disk/Windows.old",
    ] {
        let found = found_at(Platform::Windows, &WINDOWS, data);
        assert!(found.is_ok(), "{data}: {found:?}");
    }
    // Where the program is not elevated nothing is judged.
    assert!(found_at(Platform::Linux, &[("HOME", "/home/x")], "/apps").is_ok());
}

#[test]
fn without_data_dir_the_data_folder_is_inside_the_folder_of_the_user() {
    for local in ["/elsewhere", "/local2", "/"] {
        // The variable of the profile is not what tells the folder of the user.
        let set = [
            ("LOCALAPPDATA", local),
            ("USERPROFILE", local),
            ("ProgramData", "/all"),
        ];
        let refused = found(Platform::Windows, &set);
        let outside = matches!(refused, Err(PlatformError::DataOutsideProfile { .. }));
        assert!(outside, "{local}: {refused:?}");
        refused_naming(refused, "infopanel-rs");
        // Asked for, it may be anywhere else.
        let data = PathBuf::from(local).join("infopanel-rs");
        assert!(found_at(Platform::Windows, &set, data).is_ok(), "{local}");
    }
    // The folder of the user itself is not inside it.
    let same = SystemFolders {
        profile: Some("/local/infopanel-rs".into()),
        ..system()
    };
    let refused = AppFolders::find(
        Platform::Windows,
        variables(&WINDOWS),
        program(),
        None,
        &same,
    );
    assert!(refused.is_err(), "{refused:?}");
}

/// What cannot be told is a refusal.
#[test]
fn folders_that_windows_does_not_tell_refuse() {
    let find = |system: &SystemFolders, data: Option<PathBuf>| {
        AppFolders::find(
            Platform::Windows,
            variables(&WINDOWS),
            program(),
            data,
            system,
        )
    };
    let data = Some(PathBuf::from("/elsewhere"));
    let unknown = [
        SystemFolders {
            windows: None,
            ..system()
        },
        SystemFolders {
            program_files: Vec::new(),
            ..system()
        },
    ];
    for missing in &unknown {
        for data in [None, data.clone()] {
            let refused = find(missing, data);
            let unknown = matches!(refused, Err(PlatformError::SystemFolderUnknown(_)));
            assert!(unknown, "{refused:?}");
        }
    }
    for profile in [None, Some(PathBuf::new()), Some("relative".into())] {
        let missing = SystemFolders {
            profile: profile.clone(),
            ..system()
        };
        let refused = find(&missing, None);
        let unknown = matches!(refused, Err(PlatformError::SystemFolderUnknown(_)));
        assert!(unknown, "{profile:?}: {refused:?}");
        // With `--data-dir` the folder of the user is not asked.
        assert!(find(&missing, data.clone()).is_ok(), "{profile:?}");
    }
}

/// A server can be another name of any folder of this computer, and a device is no
/// folder at all.
#[test]
fn a_data_folder_on_a_server_or_a_device_is_refused() {
    for data in [
        r"\\localhost\c$\data",
        "//server/share/data",
        r"\\?\C:\Users\u\data",
        "/local/NUL",
    ] {
        let refused = found_at(Platform::Windows, &WINDOWS, data);
        let unclear = matches!(refused, Err(PlatformError::UnclearDataFolder(_)));
        assert!(unclear, "{data}: {refused:?}");
        refused_naming(refused, data);
    }
    assert!(found_at(Platform::Linux, &[("HOME", "/home/x")], "//server/share").is_ok());
}

/// Seen with symbolic links; junctions are to be observed on Windows.
#[cfg(unix)]
#[test]
fn what_is_judged_is_also_where_the_data_folder_leads() {
    use std::{fs, os::unix::fs::symlink, path::Path};

    let name = format!("folders-place-{}", std::process::id());
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    drop(fs::remove_dir_all(&scratch));
    for folder in ["home/local", "outside", "programs"] {
        fs::create_dir_all(scratch.join(folder)).unwrap();
    }
    let at = |path: &str| scratch.join(path);
    symlink(at("outside"), at("home/out")).unwrap();
    symlink(at("home/local"), at("alias")).unwrap();
    symlink(at("programs"), at("home/into")).unwrap();
    symlink(at("programs"), at("programs-link")).unwrap();
    let windows = SystemFolders {
        profile: Some(at("home")),
        program_files: vec![at("programs-link")],
        windows: Some(at("windows")),
        on_network: None,
        user: system().user,
    };
    let find = |local: &str, data: Option<PathBuf>| {
        let local = at(local).to_str().unwrap().to_owned();
        let set = [("LOCALAPPDATA", local.as_str()), ("ProgramData", "/all")];
        AppFolders::find(
            Platform::Windows,
            variables(&set),
            program(),
            data,
            &windows,
        )
    };
    let out = find("home/out", None);
    let inside = find("alias", None);
    let through = find("home/local", Some(at("home/into/data")));
    let told_by_link = find("home/local", Some(at("programs/data")));
    fs::remove_dir_all(&scratch).unwrap();
    let outside = matches!(out, Err(PlatformError::DataOutsideProfile { .. }));
    assert!(outside, "{out:?}");
    assert!(inside.is_ok(), "{inside:?}");
    for found in [through, told_by_link] {
        let among = matches!(found, Err(PlatformError::DataAmongSystem { .. }));
        assert!(among, "{found:?}");
    }
}
