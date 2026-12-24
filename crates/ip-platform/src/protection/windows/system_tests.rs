//! The judgement on the real folders of Windows with made up permissions, as those of
//! Wine never pass, run under Wine. On Windows it writes under `Program Files` and makes
//! a link, so it needs an administrator. What real Windows answers is still to be
//! observed.

#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::windows::fs::symlink_dir;
use std::path::{Path, PathBuf};

use super::System;
use crate::{Disk, Element, PlatformError, Security, judge_program};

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
    assert!(System.list(&installed.0.join("missing")).is_none());
    assert!(System.read(&installed.0.join("missing")).is_none());
    let elsewhere = std::env::current_exe().unwrap();
    let found = judge_program(&elsewhere, &Trusting);
    assert!(
        matches!(found, Err(PlatformError::OutsideProgramFiles(_))),
        "{found:?}"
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
