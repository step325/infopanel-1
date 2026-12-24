//! The walk of the whole folder of the program, on a made up disk. That Windows lists
//! the folder and tells a reparse point is in `src/protection/windows/system_tests.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod acl;
mod disk;

use std::path::{Path, PathBuf};

use acl::*;
use disk::{ARCHIVE, DIRECTORY, Fake, REPARSE_POINT};
use ip_platform::{MAX_ENTRIES, PlatformError};

const PLUGINS: &str = "/disk/Program Files/infopanel-rs/plugins";
const INNER: &str = "/disk/Program Files/infopanel-rs/plugins/one";
const DLL: &str = "/disk/Program Files/infopanel-rs/plugins/one/a.dll";

fn tree() -> Fake {
    let mut fake = Fake::installed();
    fake.folder(PLUGINS);
    fake.folder(INNER);
    fake.file(DLL);
    fake
}

fn refused_at(fake: &Fake) -> Option<PathBuf> {
    match fake.judge(PROGRAM) {
        Err(PlatformError::UnprotectedProgram(at)) => Some(at),
        Ok(_) => None,
        other => panic!("{other:?}"),
    }
}

fn at(path: &str) -> Option<PathBuf> {
    Some(PathBuf::from(path))
}

fn open_to_users(path: &str, mask: u32) -> ip_platform::Security {
    granting(usual(Path::new(path)), EVERYONE, mask, false)
}

#[test]
fn a_tree_that_is_all_protected_is_accepted() {
    assert_eq!(refused_at(&tree()), None);
}

#[test]
fn a_nested_file_that_users_can_write_refuses() {
    let mut fake = tree();
    fake.set(DLL, ARCHIVE, open_to_users(DLL, MODIFY));
    assert_eq!(refused_at(&fake), at(DLL));
}

#[test]
fn a_subfolder_of_another_owner_refuses() {
    let mut fake = tree();
    let mut owned = usual(Path::new(INNER));
    owned.owner = USER.to_owned();
    fake.set(INNER, DIRECTORY, owned);
    assert_eq!(refused_at(&fake), at(INNER));
}

/// Each file has the rule of the executable, each folder that of its folder:
/// `WRITE_EA` (0x10) matters only on the first, `DELETE_CHILD` (0x40) on the second,
/// `WRITE_ATTRIBUTES` (0x100) on both: it is enough to make an empty folder a junction.
#[test]
fn files_and_folders_inside_have_their_own_rules() {
    for (path, attributes, mask, refused) in [
        (DLL, ARCHIVE, 0x10, true),
        (DLL, ARCHIVE, 0x40, false),
        (INNER, DIRECTORY, 0x40, true),
        (INNER, DIRECTORY, 0x10, false),
        (INNER, DIRECTORY, 0x100, true),
        (DLL, ARCHIVE, 0x100, true),
    ] {
        let mut fake = tree();
        fake.set(path, attributes, open_to_users(path, mask));
        let expected = refused.then(|| PathBuf::from(path));
        assert_eq!(refused_at(&fake), expected, "{path} {mask:#x}");
    }
}

/// A junction, a symbolic link or any other reparse point, whatever its permissions;
/// a device (0x40) too.
#[test]
fn a_link_or_a_junction_inside_refuses() {
    for (path, attributes) in [
        (INNER, DIRECTORY | REPARSE_POINT),
        (DLL, ARCHIVE | REPARSE_POINT),
        (DLL, 0x40),
    ] {
        let mut fake = tree();
        fake.set(path, attributes, usual(Path::new(path)));
        assert_eq!(refused_at(&fake), at(path), "{attributes:#x}");
    }
}

#[test]
fn what_cannot_be_read_or_listed_refuses() {
    for path in [DLL, INNER] {
        let mut fake = tree();
        fake.unreadable.insert(path.into());
        assert_eq!(refused_at(&fake), at(path), "{path}");
    }
}

#[test]
fn a_name_that_windows_would_read_as_another_refuses() {
    for name in ["a.", "a ", "NUL", "com1.dll"] {
        let mut fake = tree();
        let path = format!("{INNER}/{name}");
        fake.file(&path);
        assert_eq!(refused_at(&fake), at(&path), "{name:?}");
    }
}

/// The names are taken in order, each folder with what it holds before the next.
#[test]
fn the_first_element_that_is_not_protected_is_named() {
    let mut fake = tree();
    let late = "/disk/Program Files/infopanel-rs/z.dll";
    fake.file(late);
    fake.set(late, ARCHIVE, open_to_users(late, MODIFY));
    fake.set(DLL, ARCHIVE, open_to_users(DLL, MODIFY));
    assert_eq!(refused_at(&fake), at(DLL));
}

#[test]
fn more_elements_than_the_limit_are_refused() {
    assert_eq!(MAX_ENTRIES, 20_000);
    // The program is one of them.
    let mut fake = Fake::installed();
    for number in 1..MAX_ENTRIES {
        fake.file(&format!("{FOLDER}/{number}.png"));
    }
    assert_eq!(refused_at(&fake), None);
    fake.folder(PLUGINS);
    assert_crowded(&fake);
    // Neither of two folders is over the limit, both together are.
    let mut fake = Fake::installed();
    for folder in ["one", "two"] {
        for number in 0..MAX_ENTRIES / 2 {
            fake.file(&format!("{FOLDER}/{folder}/{number}.png"));
        }
    }
    assert_crowded(&fake);
}

/// The folder is under `Program Files` already: what helps is to take out of it what is
/// not of the program.
fn assert_crowded(fake: &Fake) {
    let found = fake.judge(PROGRAM);
    assert!(
        matches!(&found, Err(PlatformError::CrowdedProgramFolder(at)) if at == &PathBuf::from(FOLDER)),
        "{found:?}"
    );
    let said = found.unwrap_err().to_string();
    assert!(said.contains("not of the program"), "{said}");
    assert!(said.contains("new, empty folder"), "{said}");
    assert!(!said.contains("copy the folder"), "{said}");
}
