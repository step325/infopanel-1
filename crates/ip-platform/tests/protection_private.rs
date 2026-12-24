//! The folder where the plugin hosts of one user write: only administrators and the
//! system read or change it. The nearest tests are those of `protection_ensure.rs`,
//! about the folder of the plugins, which the users read.

#![allow(clippy::unwrap_used, clippy::panic)]

mod acl;
mod disk;

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use acl::*;
use disk::{DIRECTORY, Fake, REPARSE_POINT};
use ip_platform::{
    Disk, Element, Grant, Making, PlatformError, Security, ensure_private_judged,
    judge_private_tree, judge_tree,
};

const SHARED: &str = "/disk/ProgramData/infopanel-rs";
const HOSTS: &str = "/disk/ProgramData/infopanel-rs/hosts";
const MINE: &str = "/disk/ProgramData/infopanel-rs/hosts/S-1-5-21-1-2-3-1001";
const LOG: &str = "/disk/ProgramData/infopanel-rs/hosts/S-1-5-21-1-2-3-1001/a.log";
const ADMINISTRATORS: &str = "S-1-5-32-544";
const USERS: &str = "S-1-5-32-545";

fn private() -> Security {
    let all = |sid: &str| Grant {
        sid: sid.to_owned(),
        mask: FULL,
        inherit_only: false,
    };
    Security {
        owner: ADMINISTRATORS.to_owned(),
        grants: Some(vec![all(ADMINISTRATORS), all("S-1-5-18")]),
    }
}

fn made() -> Fake {
    let mut fake = Fake::installed();
    fake.folder(MINE);
    fake.file(LOG);
    for folder in [HOSTS, MINE] {
        fake.set(folder, DIRECTORY, private());
    }
    fake.set(LOG, 0x20, private());
    fake
}

fn judged(fake: &Fake) -> Result<(), PlatformError> {
    judge_private_tree(Path::new(MINE), fake)
}

fn not_private(done: &Result<(), PlatformError>, at: &str) -> bool {
    matches!(done, Err(PlatformError::NotPrivate(path)) if path == Path::new(at))
}

#[test]
fn what_only_administrators_and_the_system_are_granted_passes() {
    judged(&made()).unwrap();
}

#[test]
fn any_grant_to_others_is_refused_even_to_read() {
    for (at, attributes) in [(HOSTS, DIRECTORY), (MINE, DIRECTORY), (LOG, 0x20)] {
        for (sid, inherit_only) in [(USERS, false), (EVERYONE, true), (AUTHENTICATED, false)] {
            let mut fake = made();
            let open = granting(private(), sid, 0x12_00a9, inherit_only);
            fake.set(at, attributes, open);
            let done = judged(&fake);
            assert!(not_private(&done, at), "{at} {sid}: {done:?}");
        }
    }
    let mut fake = made();
    let mut none = private();
    none.grants = None;
    fake.set(LOG, 0x20, none);
    assert!(
        not_private(&judged(&fake), LOG),
        "no list grants everything"
    );
}

/// A log rotated while the folder is walked is not there when it is read; what is there
/// and cannot be read still refuses, and so does a gone entry of the plugins.
#[test]
fn an_entry_gone_during_the_walk_is_skipped_and_nothing_else_is() {
    let old = format!("{MINE}/old");
    let inner = format!("{old}/b.log");
    let mut fake = made();
    fake.folder(&old);
    fake.file(&inner);
    fake.set(&old, DIRECTORY, private());
    fake.set(&inner, 0x20, private());
    for gone in [LOG, old.as_str()] {
        fake.gone = [PathBuf::from(gone)].into();
        judged(&fake).unwrap();
    }
    fake.gone.clear();
    fake.unreadable = [PathBuf::from(LOG)].into();
    let done = judged(&fake);
    assert!(done.is_err(), "{done:?}");
    fake.unreadable.clear();
    fake.gone = [PathBuf::from(MINE)].into();
    assert!(judged(&fake).is_err(), "the folder itself");
    let mut plugins = Fake::installed();
    plugins.folder("/disk/ProgramData/infopanel-rs/plugins/a");
    plugins.gone = [PathBuf::from("/disk/ProgramData/infopanel-rs/plugins/a")].into();
    let done = judge_tree(
        Path::new("/disk/ProgramData/infopanel-rs/plugins"),
        &plugins,
    );
    assert!(done.is_err(), "{done:?}");
}

/// A disk that the making changes.
struct Changing(RefCell<Fake>);

impl Disk for Changing {
    fn resolve(&self, path: &Path) -> Option<PathBuf> {
        self.0.borrow().resolve(path)
    }

    fn on_fixed_drive(&self, path: &Path) -> bool {
        self.0.borrow().on_fixed_drive(path)
    }

    fn program_folders(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    fn list(&self, folder: &Path) -> Option<Vec<PathBuf>> {
        self.0.borrow().list(folder)
    }

    fn read(&self, path: &Path) -> Option<Element> {
        self.0.borrow().read(path)
    }
}

/// Runs the making; restricting a folder gives it the private permissions.
fn ensure(fake: Fake) -> (Result<(), PlatformError>, Vec<(String, Making)>) {
    let disk = Changing(RefCell::new(fake));
    let asked = RefCell::new(Vec::new());
    let done = ensure_private_judged(Path::new(MINE), &disk, |path, making| {
        let path_text = path.to_string_lossy().into_owned();
        asked.borrow_mut().push((path_text.clone(), making));
        if making == Making::Restrict {
            disk.0.borrow_mut().set(&path_text, DIRECTORY, private());
        }
        Ok(())
    });
    (done, asked.into_inner())
}

#[test]
fn the_shared_folder_is_made_first_and_then_the_private_ones() {
    let (done, asked) = ensure(made());
    done.unwrap();
    let wanted = [
        (SHARED, Making::Shared),
        (HOSTS, Making::Private),
        (MINE, Making::Private),
    ];
    assert_eq!(asked, wanted.map(|(path, how)| (path.to_owned(), how)));
}

#[test]
fn a_wider_folder_of_administrators_is_restricted_and_one_of_others_refused() {
    let wide = granting(private(), USERS, 0x12_00a9, false);
    for owner in [ADMINISTRATORS, "S-1-5-18"] {
        let mut fake = made();
        let mut wide = wide.clone();
        wide.owner = owner.to_owned();
        fake.set(HOSTS, DIRECTORY, wide);
        let (done, asked) = ensure(fake);
        done.unwrap();
        assert!(
            asked.contains(&(HOSTS.to_owned(), Making::Restrict)),
            "{owner}"
        );
    }
    let mut owned = wide;
    owned.owner = USER.to_owned();
    for (attributes, security) in [(DIRECTORY, owned), (DIRECTORY | REPARSE_POINT, private())] {
        let mut fake = made();
        fake.set(HOSTS, attributes, security);
        let (done, asked) = ensure(fake);
        assert!(done.is_err(), "{done:?}");
        // Nothing is changed, and nothing made inside.
        assert_eq!(asked.last().unwrap(), &(HOSTS.to_owned(), Making::Private));
    }
}
