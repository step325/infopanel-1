//! Which folders an elevated start may run from, on made up permission lists. That
//! Windows gives these lists is read in `protection_windows.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod acl;

use std::path::{Path, PathBuf};

use acl::*;
use ip_platform::{Security, first_unprotected, local_path};

/// The first element of [`PROGRAM`] found unprotected when `at` has `security` and the
/// rest is as under `Program Files`.
fn judged(at: &str, security: Option<Security>) -> Option<PathBuf> {
    first_unprotected(Path::new(PROGRAM), |path| {
        if path == Path::new(at) {
            security.clone()
        } else {
            Some(usual(path))
        }
    })
}

fn found(at: &str) -> Option<PathBuf> {
    Some(PathBuf::from(at))
}

#[test]
fn a_program_files_folder_is_protected() {
    assert_eq!(
        first_unprotected(Path::new(PROGRAM), |p| Some(usual(p))),
        None
    );
}

#[test]
fn a_folder_of_the_profile_of_the_user_is_not() {
    let profile = |path: &Path| {
        let mut security = usual(path);
        if path.starts_with("/disk/Program Files") {
            security = granting(security, USER, FULL, false);
        }
        Some(security)
    };
    assert_eq!(
        first_unprotected(Path::new(PROGRAM), profile),
        found(PROGRAM)
    );
}

#[test]
fn creating_folders_at_the_root_of_the_disk_is_allowed() {
    let root = granting(usual(Path::new("/")), AUTHENTICATED, ADD_FOLDER, false);
    assert_eq!(judged("/", Some(root)), None);
}

#[test]
fn a_user_who_owns_an_element_can_change_it() {
    for at in [PROGRAM, FOLDER, ABOVE, "/"] {
        let mut owned = usual(Path::new(at));
        owned.owner = USER.to_owned();
        assert_eq!(judged(at, Some(owned)), found(at), "{at}");
    }
}

#[test]
fn no_permission_list_or_nothing_read_is_not_protected() {
    for at in [PROGRAM, FOLDER, ABOVE, "/"] {
        let mut open = usual(Path::new(at));
        open.grants = None;
        assert_eq!(judged(at, Some(open)), found(at), "{at}");
        assert_eq!(judged(at, None), found(at), "{at}");
    }
}

#[test]
fn an_entry_only_for_what_is_created_inside_does_not_count() {
    for at in [PROGRAM, FOLDER, ABOVE] {
        let inherited = granting(usual(Path::new(at)), EVERYONE, FULL, true);
        assert_eq!(judged(at, Some(inherited)), None, "{at}");
    }
}

#[test]
fn everyone_who_may_modify_a_folder_above_can_move_the_program() {
    let modify = granting(usual(Path::new(ABOVE)), EVERYONE, MODIFY, false);
    assert_eq!(judged(ABOVE, Some(modify)), found(ABOVE));
}

/// What each element refuses to others, bit by bit.
#[test]
fn each_element_has_its_forbidden_rights() {
    let rows: [(&str, &[u32], &[u32]); 4] = [
        (PROGRAM, &FORBIDDEN_PROGRAM, &ALLOWED_PROGRAM),
        (FOLDER, &FORBIDDEN_FOLDER, &ALLOWED_FOLDER),
        (ABOVE, &FORBIDDEN_ABOVE, &ALLOWED_ABOVE),
        ("/", &FORBIDDEN_ROOT, &ALLOWED_ROOT),
    ];
    for (at, forbidden, allowed) in rows {
        for (masks, expected) in [(forbidden, found(at)), (allowed, None)] {
            for &mask in masks {
                let security = granting(usual(Path::new(at)), USER, mask, false);
                assert_eq!(judged(at, Some(security)), expected, "{at} {mask:#x}");
            }
        }
    }
}

/// With the program at the root of the disk, the root is its folder.
#[test]
fn the_root_that_holds_the_program_is_judged_as_its_folder() {
    let root = |path: &Path| {
        let security = usual(path);
        Some(match path == Path::new("/") {
            true => granting(security, AUTHENTICATED, ADD_FOLDER, false),
            false => security,
        })
    };
    assert_eq!(first_unprotected(Path::new("/a.exe"), root), found("/"));
    let alone = first_unprotected(Path::new("/"), |p| Some(usual(p)));
    assert_eq!(alone, found("/"));
}

#[test]
fn only_a_plain_path_of_a_drive_is_local() {
    let plain = PathBuf::from(r"C:\Program Files\a\a.exe");
    assert_eq!(
        local_path(r"\\?\C:\Program Files\a\a.exe"),
        Some(plain.clone())
    );
    assert_eq!(local_path(r"C:\Program Files\a\a.exe"), Some(plain));
    for path in [
        r"\\?\UNC\server\share\a.exe",
        r"\\server\share\a.exe",
        r"\\?\Volume{0f0f0f0f-0000-0000-0000-100000000000}\a.exe",
        r"\\.\C:\a.exe",
        "/home/me/a.exe",
        "a.exe",
        r"C:a.exe",
        // Read without the prefix, Windows would take these for another folder.
        r"\\?\C:\tools.\a.exe",
        r"\\?\C:\tools \a.exe",
        // A `/` parts two names as well: no `..` or `.` hides behind it.
        r"C:\x/../a.exe",
        r"C:\x\./a.exe",
        r"C:\tools./a.exe",
    ] {
        assert_eq!(local_path(path), None, "{path}");
    }
}

/// An identifier that only begins like a trusted one, or is the beginning of one.
#[test]
fn a_identifier_is_trusted_only_as_a_whole() {
    for sid in [
        "S-1-5-32-5440",
        "S-1-5-32-54",
        "S-1-5-180",
        "S-1-5-1",
        "S-1-5-80-956008885-3418522649-1831038044-1853292631-22714784640",
    ] {
        let mut owned = usual(Path::new(PROGRAM));
        owned.owner = sid.to_owned();
        assert_eq!(judged(PROGRAM, Some(owned)), found(PROGRAM), "{sid}");
        let granted = granting(usual(Path::new(PROGRAM)), sid, FULL, false);
        assert_eq!(judged(PROGRAM, Some(granted)), found(PROGRAM), "{sid}");
    }
}
