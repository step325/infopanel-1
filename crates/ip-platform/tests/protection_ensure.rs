//! The making of the folder of the added plugins, on a made up disk: what is created, in
//! which order, and what is refused.

#![allow(clippy::unwrap_used, clippy::panic)]

mod acl;
mod disk;

use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

use acl::*;
use disk::{DIRECTORY, Fake, REPARSE_POINT};
use ip_platform::{PlatformError, ensure_judged, judge_folder, judge_tree};

const OWN: &str = "/disk/ProgramData/infopanel-rs";
const PLUGINS: &str = "/disk/ProgramData/infopanel-rs/plugins";

fn made() -> Fake {
    let mut fake = Fake::installed();
    fake.folder(PLUGINS);
    fake
}

/// Runs the making, noting what it asks to create; `fails` cannot be created.
fn ensure(fake: &Fake, folder: &str, fails: &str) -> (Result<(), PlatformError>, Vec<PathBuf>) {
    let asked = RefCell::new(Vec::new());
    let done = ensure_judged(Path::new(folder), fake, |path| {
        asked.borrow_mut().push(path.to_path_buf());
        if path == Path::new(fails) {
            return Err(io::Error::other("no"));
        }
        Ok(())
    });
    (done, asked.into_inner())
}

#[test]
fn the_folder_of_the_program_is_made_first_and_then_that_of_the_plugins() {
    let (done, asked) = ensure(&made(), PLUGINS, "");
    done.unwrap();
    assert_eq!(asked, [Path::new(OWN), Path::new(PLUGINS)]);
}

#[test]
fn nothing_is_made_inside_a_folder_of_others_or_a_link() {
    let mut taken = made();
    let mut owned = usual(Path::new(OWN));
    owned.owner = USER.to_owned();
    taken.set(OWN, DIRECTORY, owned);
    let mut open = made();
    open.set(
        OWN,
        DIRECTORY,
        granting(usual(Path::new(OWN)), EVERYONE, MODIFY, false),
    );
    let mut linked = made();
    linked.set(OWN, DIRECTORY | REPARSE_POINT, usual(Path::new(OWN)));
    for fake in [taken, open, linked] {
        let (done, asked) = ensure(&fake, PLUGINS, "");
        assert!(
            matches!(&done, Err(PlatformError::UnprotectedPlugins(at)) if at == Path::new(OWN)),
            "{done:?}"
        );
        assert_eq!(asked, [Path::new(OWN)]);
    }
}

/// An existing folder keeps what it has, and is judged: `create` changes nothing there.
#[test]
fn an_existing_folder_that_is_not_protected_is_refused() {
    let mut fake = made();
    let open = granting(usual(Path::new(PLUGINS)), AUTHENTICATED, MODIFY, false);
    fake.set(PLUGINS, DIRECTORY, open);
    let (done, _) = ensure(&fake, PLUGINS, "");
    assert!(
        matches!(&done, Err(PlatformError::UnprotectedPlugins(at)) if at == Path::new(PLUGINS)),
        "{done:?}"
    );
}

#[test]
fn a_folder_that_cannot_be_made_is_an_error() {
    for fails in [OWN, PLUGINS] {
        let (done, asked) = ensure(&made(), PLUGINS, fails);
        assert!(
            matches!(done, Err(PlatformError::System { .. })),
            "{done:?}"
        );
        assert_eq!(asked.last().unwrap(), Path::new(fails));
    }
}

#[test]
fn an_odd_path_or_one_at_the_root_makes_nothing() {
    for odd in ["relative/plugins", "/disk/../plugins", "/plugins", "/"] {
        let (done, asked) = ensure(&made(), odd, "");
        assert!(done.is_err(), "{odd}");
        assert!(asked.is_empty(), "{odd}: {asked:?}");
    }
}

/// The user is told what to do, and nothing of the advice for the program.
#[test]
fn a_refusal_says_how_to_get_out_of_it() {
    let said = PlatformError::UnprotectedPlugins(PLUGINS.into()).to_string();
    assert!(
        said.contains(PLUGINS) && said.contains("as an administrator"),
        "{said}"
    );
    assert!(!said.contains("Program Files"), "{said}");
    let said = PlatformError::CrowdedPluginFolder(PLUGINS.into()).to_string();
    assert!(said.contains(PLUGINS) && said.contains("remove"), "{said}");
}

/// For a removal: what only administrators can change may be taken away even when one of
/// its files could be changed by others, which the whole judgement refuses.
#[test]
fn the_folder_alone_is_judged_without_what_is_inside() {
    let dll = format!("{PLUGINS}/one/a.dll");
    let with = |path: &str, attributes: u32, mask: u32| {
        let mut fake = made();
        fake.file(&dll);
        let security = granting(usual(Path::new(path)), EVERYONE, mask, false);
        fake.set(path, attributes, security);
        fake
    };
    let alone = |fake: &Fake| judge_folder(Path::new(PLUGINS), fake).is_ok();
    let fake = with(&dll, disk::ARCHIVE, FORBIDDEN_PROGRAM[0]);
    assert!(judge_tree(Path::new(PLUGINS), &fake).is_err() && alone(&fake));
    assert!(!alone(&with(PLUGINS, DIRECTORY, FORBIDDEN_FOLDER[0])));
    assert!(!alone(&with(OWN, DIRECTORY, FORBIDDEN_ABOVE[0])));
}
