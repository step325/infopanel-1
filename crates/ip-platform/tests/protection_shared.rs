//! The shared folder under `ProgramData` is trusted only if this program made it, as a
//! mark that only administrators write tells. Another program without rights can leave
//! there a folder that looks as good: it is set aside. The nearest tests are those of
//! `protection_ensure.rs`, which judge what a folder is granted and not who made it.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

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
    /// The lock cannot be had.
    locked_out: bool,
    held: Rc<Cell<bool>>,
    /// Looks and changes made while the lock was not held.
    unlocked: Cell<u32>,
}

/// The lock of the fake, held until dropped.
struct Held(Rc<Cell<bool>>);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.set(false);
    }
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

    fn used(&self) {
        let outside = u32::from(!self.held.get());
        self.unlocked.set(self.unlocked.get() + outside);
    }

    fn at(&self, path: &str) -> Option<String> {
        self.folders.borrow().get(Path::new(path)).cloned()
    }
}

impl SharedSystem for Fake {
    type Held = Held;

    fn lock(&self) -> io::Result<Held> {
        if self.locked_out || self.held.replace(true) {
            return Err(io::Error::other("the lock is taken"));
        }
        Ok(Held(Rc::clone(&self.held)))
    }

    fn identity(&self, path: &Path) -> io::Result<Option<String>> {
        self.used();
        Ok(self.folders.borrow().get(path).cloned())
    }

    fn create_new(&self, path: &Path) -> io::Result<bool> {
        self.used();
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
        self.used();
        if self.stuck {
            return Err(io::Error::other("in use"));
        }
        let mut folders = self.folders.borrow_mut();
        let moved = folders.remove(from).unwrap();
        folders.insert(to.into(), moved);
        Ok(())
    }

    fn mark(&self) -> io::Result<Option<String>> {
        self.used();
        Ok(self.mark.borrow().clone())
    }

    fn set_mark(&self, identity: &str) -> io::Result<()> {
        self.used();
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

/// Two elevated programs at their first start would otherwise set aside the folder each
/// other had just made and not yet marked.
#[test]
fn the_folder_is_settled_under_one_lock_and_not_at_all_without_it() {
    for fake in [
        Fake::with(&[], None),
        Fake::with(&[(SHARED, "planted")], None),
        Fake::with(&[(SHARED, "a")], Some("a")),
    ] {
        settle(&fake).unwrap();
        assert_eq!(fake.unlocked.get(), 0);
        assert!(!fake.held.get(), "given back");
    }
    let mut fake = Fake::with(&[(SHARED, "planted")], None);
    fake.locked_out = true;
    let said = settle(&fake).unwrap_err().to_string();
    assert!(said.contains(SHARED), "{said}");
    assert_eq!(fake.at(SHARED).unwrap(), "planted");
    assert_eq!(fake.made.get(), 0);
}
