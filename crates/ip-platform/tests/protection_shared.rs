//! The shared folder under `ProgramData` is trusted only if this program made it, as a
//! mark that only administrators write tells. Another program without rights can leave
//! there a folder that looks as good: it is set aside. The nearest tests are those of
//! `protection_ensure.rs`, which judge what a folder is granted and not who made it.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use ip_platform::{PlatformError, SharedSystem, check_ours, settle_shared};

const SHARED: &str = "/disk/ProgramData/infopanel-rs";

/// Folders by path, each with an identity, and the mark.
#[derive(Default)]
struct Fake {
    folders: RefCell<BTreeMap<PathBuf, String>>,
    mark: RefCell<Option<String>>,
    made: Cell<u32>,
    stuck: bool,
    /// Somebody else makes the folder just before we do.
    raced: bool,
}

impl Fake {
    fn with(folders: &[(&str, &str)], mark: Option<&str>) -> Self {
        let fake = Self::default();
        for (path, identity) in folders {
            let path = PathBuf::from(path);
            fake.folders
                .borrow_mut()
                .insert(path, (*identity).to_owned());
        }
        *fake.mark.borrow_mut() = mark.map(str::to_owned);
        fake
    }

    fn at(&self, path: &str) -> Option<String> {
        self.folders.borrow().get(Path::new(path)).cloned()
    }
}

impl SharedSystem for Fake {
    fn identity(&self, path: &Path) -> io::Result<Option<String>> {
        Ok(self.folders.borrow().get(path).cloned())
    }

    fn create_new(&self, path: &Path) -> io::Result<bool> {
        let mut folders = self.folders.borrow_mut();
        if self.raced {
            folders.insert(path.into(), "theirs".to_owned());
        }
        if folders.contains_key(path) {
            return Ok(false);
        }
        self.made.set(self.made.get() + 1);
        folders.insert(path.into(), format!("new-{}", self.made.get()));
        Ok(true)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        if self.stuck {
            return Err(io::Error::other("in use"));
        }
        let mut folders = self.folders.borrow_mut();
        let moved = folders.remove(from).unwrap();
        folders.insert(to.into(), moved);
        Ok(())
    }

    fn mark(&self) -> io::Result<Option<String>> {
        Ok(self.mark.borrow().clone())
    }

    fn set_mark(&self, identity: &str) -> io::Result<()> {
        *self.mark.borrow_mut() = Some(identity.to_owned());
        Ok(())
    }
}

fn settle(fake: &Fake) -> Result<Option<PathBuf>, PlatformError> {
    settle_shared(Path::new(SHARED), fake)
}

#[test]
fn the_folder_we_made_stays_and_a_missing_one_is_made_and_marked() {
    let ours = Fake::with(&[(SHARED, "a")], Some("a"));
    assert_eq!(settle(&ours).unwrap(), None);
    assert_eq!(
        (ours.at(SHARED).unwrap().as_str(), ours.made.get()),
        ("a", 0)
    );
    // With no mark yet, or with that of a folder since deleted.
    for mark in [None, Some("deleted")] {
        let fake = Fake::with(&[], mark);
        assert_eq!(settle(&fake).unwrap(), None, "{mark:?}");
        assert_eq!(fake.mark.borrow().as_deref(), Some("new-1"));
        check_ours(Path::new(SHARED), &fake).unwrap();
    }
}

#[test]
fn a_folder_we_did_not_make_is_set_aside_and_made_again() {
    for mark in [None, Some("another")] {
        let first = format!("{SHARED}.set-aside-1");
        let fake = Fake::with(&[(SHARED, "planted"), (&first, "old")], mark);
        assert!(check_ours(Path::new(SHARED), &fake).is_err(), "{mark:?}");
        let aside = PathBuf::from(format!("{SHARED}.set-aside-2"));
        assert_eq!(settle(&fake).unwrap(), Some(aside.clone()), "{mark:?}");
        assert_eq!(fake.at(aside.to_str().unwrap()).unwrap(), "planted");
        assert_eq!(fake.at(&first).unwrap(), "old");
        assert_eq!(fake.at(SHARED).unwrap(), "new-1");
        assert_eq!(fake.mark.borrow().as_deref(), Some("new-1"));
    }
}

#[test]
fn what_cannot_be_set_aside_or_is_made_by_another_is_refused_and_never_marked() {
    let mut stuck = Fake::with(&[(SHARED, "planted")], None);
    stuck.stuck = true;
    let mut raced = Fake::with(&[], None);
    raced.raced = true;
    for fake in [stuck, raced] {
        let refused = settle(&fake);
        let said = refused.unwrap_err().to_string();
        assert!(
            said.contains(SHARED) && said.contains("as an administrator"),
            "{said}"
        );
        assert_eq!(fake.mark.borrow().as_deref(), None);
        assert_eq!(fake.made.get(), 0);
    }
}
