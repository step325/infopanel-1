//! The folder of the added plugins, on a made up disk: the rules of the folder of the
//! program, on a folder that is anywhere. The paths are made up so that Linux splits
//! them; the real disk is in `src/protection/windows/tests.rs`.

#![allow(clippy::unwrap_used, clippy::panic)]

mod acl;
mod disk;

use std::path::{Path, PathBuf};

use acl::*;
use disk::{ARCHIVE, DIRECTORY, Fake, REPARSE_POINT};
use ip_platform::{MAX_ENTRIES, PlatformError, Security, judge_tree};

const PROGRAM_DATA: &str = "/disk/ProgramData";
const OWN: &str = "/disk/ProgramData/infopanel-rs";
const PLUGINS: &str = "/disk/ProgramData/infopanel-rs/plugins";
const ONE: &str = "/disk/ProgramData/infopanel-rs/plugins/one";
const DLL: &str = "/disk/ProgramData/infopanel-rs/plugins/one/a.dll";
const DEVICE: u32 = 0x40;

fn plugins() -> Fake {
    let mut fake = Fake::installed();
    fake.folder(PLUGINS);
    fake.folder(ONE);
    fake.file(DLL);
    fake
}

fn judge(fake: &Fake, folder: &str) -> Result<(), PlatformError> {
    judge_tree(Path::new(folder), fake)
}

/// The element named by the refusal; `None` if the folder is accepted.
fn refused_at(fake: &Fake) -> Option<PathBuf> {
    match judge(fake, PLUGINS) {
        Err(PlatformError::UnprotectedPlugins(at)) => Some(at),
        Ok(()) => None,
        other => panic!("{other:?}"),
    }
}

fn at(path: &str) -> Option<PathBuf> {
    Some(PathBuf::from(path))
}

fn open(path: &str, mask: u32) -> Security {
    granting(usual(Path::new(path)), EVERYONE, mask, false)
}

fn with(path: &str, attributes: u32, security: Security) -> Fake {
    let mut fake = plugins();
    fake.set(path, attributes, security);
    fake
}

/// Unlike the program, it needs not be under `Program Files`, and `%` is nothing here.
#[test]
fn a_protected_folder_anywhere_is_accepted() {
    let mut fake = plugins();
    fake.program_folders.clear();
    assert_eq!(refused_at(&fake), None);
}

#[test]
fn the_folder_and_what_it_holds_are_judged_as_that_of_the_program() {
    for (path, masks, allowed) in [
        (PLUGINS, &FORBIDDEN_FOLDER[..], &ALLOWED_FOLDER[..]),
        (ONE, &FORBIDDEN_FOLDER[..], &ALLOWED_FOLDER[..]),
        (DLL, &FORBIDDEN_PROGRAM[..], &ALLOWED_PROGRAM[..]),
    ] {
        let kind = if path == DLL { ARCHIVE } else { DIRECTORY };
        for &mask in masks {
            let fake = with(path, kind, open(path, mask));
            assert_eq!(refused_at(&fake), at(path), "{path} {mask:#x}");
        }
        for &mask in allowed {
            let fake = with(path, kind, open(path, mask));
            assert_eq!(refused_at(&fake), None, "{path} {mask:#x}");
        }
    }
}

/// `ProgramData` lets the users add to it: it passes, but not one that lets them take
/// away what leads to the plugins.
#[test]
fn the_folders_above_may_be_added_to_but_not_taken_away() {
    for path in [OWN, PROGRAM_DATA, "/disk"] {
        for &mask in &FORBIDDEN_ABOVE {
            let fake = with(path, DIRECTORY, open(path, mask));
            assert_eq!(refused_at(&fake), at(path), "{path} {mask:#x}");
        }
        for &mask in &ALLOWED_ABOVE {
            let fake = with(path, DIRECTORY, open(path, mask));
            assert_eq!(refused_at(&fake), None, "{path} {mask:#x}");
        }
    }
    for &mask in &FORBIDDEN_ROOT {
        let fake = with("/", DIRECTORY, open("/", mask));
        assert_eq!(refused_at(&fake), at("/"), "{mask:#x}");
    }
    for &mask in &ALLOWED_ROOT {
        let fake = with("/", DIRECTORY, open("/", mask));
        assert_eq!(refused_at(&fake), None, "{mask:#x}");
    }
}

/// A folder made by a user before the program could: it is not taken over.
#[test]
fn an_element_of_another_owner_is_named() {
    for path in ["/", PROGRAM_DATA, OWN, PLUGINS, ONE, DLL] {
        let mut owned = usual(Path::new(path));
        owned.owner = USER.to_owned();
        let kind = if path == DLL { ARCHIVE } else { DIRECTORY };
        assert_eq!(refused_at(&with(path, kind, owned)), at(path), "{path}");
    }
}

#[test]
fn a_link_or_a_device_on_the_way_or_inside_is_refused() {
    for path in ["/", PROGRAM_DATA, OWN, PLUGINS, ONE] {
        for kind in [DIRECTORY | REPARSE_POINT, DIRECTORY | DEVICE] {
            let fake = with(path, kind, usual(Path::new(path)));
            assert_eq!(refused_at(&fake), at(path), "{path} {kind:#x}");
        }
    }
    let fake = with(DLL, ARCHIVE | REPARSE_POINT, usual(Path::new(DLL)));
    assert_eq!(refused_at(&fake), at(DLL));
    // A file where a folder is to be.
    for path in [PROGRAM_DATA, OWN, PLUGINS] {
        let fake = with(path, ARCHIVE, usual(Path::new(path)));
        assert_eq!(refused_at(&fake), at(path), "{path}");
    }
}

#[test]
fn what_cannot_be_read_or_listed_is_refused() {
    let mut fake = plugins();
    fake.unreadable.insert(DLL.into());
    assert_eq!(refused_at(&fake), at(DLL));
    let mut fake = plugins();
    fake.unreadable.insert(ONE.into());
    assert_eq!(refused_at(&fake), at(ONE));
}

#[test]
fn a_disk_that_is_not_fixed_or_a_path_that_leads_elsewhere_is_refused() {
    let mut fake = plugins();
    fake.fixed = false;
    assert_eq!(refused_at(&fake), at(PLUGINS));
    for elsewhere in [None, at("/disk/Users/u/plugins")] {
        let mut fake = plugins();
        fake.resolved.insert(PLUGINS.into(), elsewhere);
        assert_eq!(refused_at(&fake), at(PLUGINS));
    }
    // The system may tell the same folder in another case.
    let mut fake = plugins();
    let upper = PLUGINS.to_ascii_uppercase();
    fake.resolved.insert(PLUGINS.into(), at(&upper));
    assert_eq!(refused_at(&fake), None);
}

/// Each would be judged as one folder and could be opened as another.
#[test]
fn an_odd_path_is_refused_before_anything_is_read() {
    for odd in [
        "disk/ProgramData/infopanel-rs/plugins",
        "/disk/ProgramData/infopanel-rs/plugins/../plugins",
        "/disk/ProgramData/./infopanel-rs/plugins",
        "/disk/ProgramData/infopanel-rs/plugins.",
        "/disk/ProgramData /infopanel-rs/plugins",
        r"\\server\share\plugins",
        "",
    ] {
        let refused = judge(&plugins(), odd);
        assert!(
            matches!(&refused, Err(PlatformError::UnprotectedPlugins(at)) if at == Path::new(odd)),
            "{odd}: {refused:?}"
        );
    }
    // The root of a disk is no folder of plugins.
    assert!(judge(&plugins(), "/").is_err());
}

#[test]
fn too_many_files_are_refused_with_their_own_words() {
    let mut fake = plugins();
    for number in 0..MAX_ENTRIES {
        fake.file(&format!("{ONE}/{number}"));
    }
    let refused = judge(&fake, PLUGINS);
    assert!(
        matches!(&refused, Err(PlatformError::CrowdedPluginFolder(at)) if at == Path::new(PLUGINS)),
        "{refused:?}"
    );
}
