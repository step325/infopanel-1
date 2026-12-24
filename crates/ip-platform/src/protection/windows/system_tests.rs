//! The judgement on the real folders of Windows with made up permissions, as those of
//! Wine never pass, run under Wine. On Windows it writes under `Program Files` and makes
//! a link, so it needs an administrator. What real Windows answers is still to be
//! observed.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::windows::fs::symlink_dir;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::System;
use crate::protection::folder::FOLDER_SDDL;
use crate::{Disk, Element, PlatformError, Security, ensure_judged, judge_program, judge_tree};

/// The real system, but every permission is that of a protected element.
struct Trusting;

impl Disk for Trusting {
    fn resolve(&self, path: &Path) -> Option<PathBuf> {
        System.resolve(path)
    }

    fn on_fixed_drive(&self, path: &Path) -> bool {
        System.on_fixed_drive(path)
    }

    fn program_folders(&self) -> Vec<PathBuf> {
        System.program_folders()
    }

    fn list(&self, folder: &Path) -> Option<Vec<PathBuf>> {
        System.list(folder)
    }

    fn read(&self, path: &Path) -> Option<Element> {
        let real = System.read(path)?;
        let security = Security {
            owner: "S-1-5-18".to_owned(),
            grants: Some(Vec::new()),
        };
        Some(Element { security, ..real })
    }
}

struct Removed(PathBuf);

impl Drop for Removed {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_system_tells_the_program_folders_the_disk_and_what_is_listed() {
    let folders = System.program_folders();
    assert!(!folders.is_empty(), "no program folder");
    let installed = Removed(folders[0].join(format!("ip-platform-test-{}", std::process::id())));
    let inner = installed.0.join("inner");
    fs::create_dir_all(&inner).unwrap();
    let program = installed.0.join("a.exe");
    fs::write(&program, "x").unwrap();
    fs::write(inner.join("b.dll"), "x").unwrap();
    assert!(System.on_fixed_drive(&program));
    // A letter with no disk behind it.
    assert!(!System.on_fixed_drive(Path::new(r"Q:\a.exe")));
    assert_eq!(judge_program(&program, &Trusting).unwrap(), program);
    let listed = System.list(&installed.0).unwrap();
    assert!(
        listed.contains(&inner) && listed.contains(&program),
        "{listed:?}"
    );
    // The attributes of a folder and of a file, as the walk reads them.
    assert_ne!(System.read(&inner).unwrap().attributes & 0x10, 0);
    assert_eq!(System.read(&program).unwrap().attributes & 0x410, 0);
    assert!(System.vanished(&installed.0.join("missing")));
    assert!(System.vanished(&installed.0.join("missing").join("below")));
    assert!(!System.vanished(&program) && !System.vanished(&inner));
    assert!(System.list(&installed.0.join("missing")).is_none());
    assert!(System.read(&installed.0.join("missing")).is_none());
    let elsewhere = std::env::current_exe().unwrap();
    let found = judge_program(&elsewhere, &Trusting);
    assert!(
        matches!(found, Err(PlatformError::OutsideProgramFiles(_))),
        "{found:?}"
    );
}

/// The variable that tells the child of the test below which folder it was given.
const GIVEN: &str = "IP_PLATFORM_PROGRAM_FILES_GIVEN";

/// A user can set the variables that name the program folders: what the judgement holds
/// for them is what the system tells. The test runs itself again with them changed.
#[test]
fn the_program_folders_are_not_those_of_the_variables() {
    if let Some(given) = std::env::var_os(GIVEN) {
        let given = System.resolve(Path::new(&given)).unwrap();
        let folders = System.program_folders();
        assert!(!folders.is_empty(), "no program folder");
        let taken = |folder: &PathBuf| (folder.as_os_str()).eq_ignore_ascii_case(given.as_os_str());
        assert!(!folders.iter().any(taken), "{folders:?}");
        return;
    }
    let name = format!("ip-program-files-{}", std::process::id());
    let given = Removed(std::env::temp_dir().join(name));
    fs::create_dir_all(&given.0).unwrap();
    let this = "protection::windows::system_tests::\
                the_program_folders_are_not_those_of_the_variables";
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", this, "--test-threads=1"])
        .env(GIVEN, &given.0)
        .env("ProgramFiles", &given.0)
        .env("ProgramW6432", &given.0)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&child.stdout);
    // A name that matched no test would succeed too.
    assert!(
        child.status.success() && said.contains("1 passed"),
        "{said}"
    );
}

/// A link to a folder inside: it is read as itself, and followed only to resolve.
#[test]
fn a_link_in_the_folder_of_the_program_is_seen_and_refused() {
    let folders = System.program_folders();
    let installed = Removed(folders[0].join(format!("ip-platform-link-{}", std::process::id())));
    let elsewhere = Removed(std::env::temp_dir().join(format!("ip-link-{}", std::process::id())));
    fs::create_dir_all(&installed.0).unwrap();
    fs::create_dir_all(&elsewhere.0).unwrap();
    let program = installed.0.join("a.exe");
    fs::write(&program, "x").unwrap();
    let link = installed.0.join("plugins");
    symlink_dir(&elsewhere.0, &link).unwrap();
    // `FILE_ATTRIBUTE_REPARSE_POINT`.
    assert_ne!(System.read(&link).unwrap().attributes & 0x400, 0);
    let found = judge_program(&program, &Trusting);
    assert!(
        matches!(&found, Err(PlatformError::UnprotectedProgram(at)) if at == &link),
        "{found:?}"
    );
}

/// The folder of the added plugins on a real disk: the root, the folders on the way and
/// their attributes pass as the system tells them, and a link does not.
#[test]
fn the_folder_of_the_plugins_is_made_and_walked_on_the_real_disk() {
    let name = format!("ip-plugins-{}", std::process::id());
    let base = Removed(std::env::temp_dir().join(name));
    fs::create_dir_all(&base.0).unwrap();
    let base_path = System.resolve(&base.0).unwrap();
    let plugins = base_path.join("infopanel-rs").join("plugins");
    let create = |path: &Path| super::create(path, FOLDER_SDDL);
    ensure_judged(&plugins, &Trusting, create).unwrap();
    assert!(plugins.is_dir());
    fs::write(plugins.join("a.dll"), "x").unwrap();
    judge_tree(&plugins, &Trusting).unwrap();
    // As made again: what is there stays.
    ensure_judged(&plugins, &Trusting, create).unwrap();
    assert!(plugins.join("a.dll").is_file());
    let elsewhere = base_path.join("elsewhere");
    fs::create_dir_all(elsewhere.join("plugins")).unwrap();
    let link = base_path.join("linked");
    symlink_dir(&elsewhere, &link).unwrap();
    for folder in [link.clone(), link.join("plugins")] {
        let found = judge_tree(&folder, &Trusting);
        assert!(
            matches!(&found, Err(PlatformError::UnprotectedPlugins(at)) if at == &link),
            "{found:?}"
        );
    }
}
