//! Which programs may be started elevated unasked: only those in a folder of their own
//! under the program folders of Windows. On a made up disk; the walk of the folder is in
//! `protection_tree.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod acl;
mod disk;

use std::path::PathBuf;

use acl::*;
use disk::Fake;
use ip_platform::PlatformError;

fn outside(found: &Result<PathBuf, PlatformError>) -> bool {
    matches!(found, Err(PlatformError::OutsideProgramFiles(_)))
}

#[test]
fn a_program_in_its_folder_under_program_files_is_accepted_as_resolved() {
    let mut fake = Fake::installed();
    fake.resolved
        .insert("/link.exe".into(), Some(PROGRAM.into()));
    assert_eq!(fake.judge("/link.exe").unwrap(), PathBuf::from(PROGRAM));
}

#[test]
fn a_protected_folder_elsewhere_is_not_enough() {
    let fake = Fake::installed();
    for program in [
        "/disk/tools/app/a.exe",
        // Begins like `Program Files` without being it.
        "/disk/Program Files Old/app/a.exe",
        // Directly in it, with no folder of its own.
        "/disk/Program Files/a.exe",
    ] {
        let found = fake.judge(program);
        assert!(outside(&found), "{program}: {found:?}");
    }
}

#[test]
fn the_folders_are_compared_part_by_part_without_case() {
    let mut fake = Fake::installed();
    fake.program_folders = vec!["/disk/PROGRAM FILES".into()];
    assert!(fake.judge(PROGRAM).is_ok());
}

#[test]
fn any_program_folder_of_the_system_will_do_and_none_refuses() {
    let mut fake = Fake::installed();
    fake.program_folders = vec!["/disk/other".into(), "/disk/Program Files".into()];
    assert!(fake.judge(PROGRAM).is_ok());
    fake.program_folders = Vec::new();
    assert!(outside(&fake.judge(PROGRAM)));
    // What the system could not say in full is not a folder that holds everything.
    fake.program_folders = vec!["".into()];
    assert!(outside(&fake.judge(PROGRAM)));
}

#[test]
fn what_cannot_be_resolved_is_refused() {
    let mut fake = Fake::installed();
    fake.resolved.insert(PROGRAM.into(), None);
    let found = fake.judge(PROGRAM);
    assert!(
        matches!(&found, Err(PlatformError::UnprotectedProgram(at)) if at.ends_with("infopanel-rs.exe")),
        "{found:?}"
    );
}

#[test]
fn a_disk_that_is_not_fixed_is_refused() {
    let mut fake = Fake::installed();
    fake.fixed = false;
    let found = fake.judge(PROGRAM);
    assert!(
        matches!(found, Err(PlatformError::UnprotectedProgram(_))),
        "{found:?}"
    );
}

#[test]
fn a_percent_in_the_path_is_refused() {
    let mut fake = Fake::installed();
    let program = "/disk/Program Files/%TEMP%/a.exe";
    fake.folders
        .insert("/disk/Program Files/%TEMP%".into(), vec![program.into()]);
    let found = fake.judge(program);
    assert!(
        matches!(found, Err(PlatformError::PercentInPath(_))),
        "{found:?}"
    );
}

#[test]
fn the_folders_above_are_still_judged() {
    let mut fake = Fake::installed();
    let open = granting(usual(ABOVE.as_ref()), EVERYONE, MODIFY, false);
    fake.set(ABOVE, disk::DIRECTORY, open);
    let found = fake.judge(PROGRAM);
    assert!(
        matches!(&found, Err(PlatformError::UnprotectedProgram(at)) if at == &PathBuf::from(ABOVE)),
        "{found:?}"
    );
}

/// The user is told to copy, not to move: a moved folder keeps its permissions.
#[test]
fn a_refusal_says_to_copy_the_folder_and_names_the_element() {
    let at = PathBuf::from("/somewhere/a.exe");
    for refusal in [
        PlatformError::UnprotectedProgram(at.clone()),
        PlatformError::OutsideProgramFiles(at.clone()),
    ] {
        let said = refusal.to_string();
        for part in [
            "/somewhere/a.exe",
            r"C:\Program Files",
            "Copy",
            "unzip",
            "do not move",
        ] {
            assert!(said.contains(part), "{part} missing from {said}");
        }
    }
    // A crowded folder is under `Program Files` already: see `protection_tree.rs`.
    let said = PlatformError::CrowdedProgramFolder(at.clone()).to_string();
    assert!(said.contains("/somewhere/a.exe"), "{said}");
    let said = PlatformError::PercentInPath(at).to_string();
    assert!(
        said.contains('%') && said.contains("/somewhere/a.exe"),
        "{said}"
    );
}
