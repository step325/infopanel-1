//! A disk and a registry made up for the tests of the shared folder.

#![allow(clippy::unwrap_used)]

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use ip_platform::SharedSystem;

pub const SHARED: &str = "/disk/ProgramData/infopanel-rs";

/// Folders by path, each with an identity, and the mark.
#[derive(Default)]
pub struct Fake {
    folders: RefCell<BTreeMap<PathBuf, String>>,
    pub mark: RefCell<Option<String>>,
    pub made: Cell<u32>,
    pub stuck: bool,
    /// Somebody else makes the folder just before we do.
    pub raced: bool,
    /// The lock cannot be had.
    pub locked_out: bool,
    /// Another copy of the program makes and marks the folder while we wait for the lock.
    pub settled_meanwhile: bool,
    pub held: Rc<Cell<bool>>,
    /// Changes made while the lock was not held.
    pub unlocked: Cell<u32>,
}

/// The lock of the fake, held until dropped.
pub struct Held(Rc<Cell<bool>>);

impl Drop for Held {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

impl Fake {
    pub fn with(folders: &[(&str, &str)], mark: Option<&str>) -> Self {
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

    fn changed(&self) {
        let outside = u32::from(!self.held.get());
        self.unlocked.set(self.unlocked.get() + outside);
    }

    pub fn at(&self, path: &str) -> Option<String> {
        self.folders.borrow().get(Path::new(path)).cloned()
    }
}

impl SharedSystem for Fake {
    type Held = Held;

    fn lock(&self) -> io::Result<Held> {
        if self.locked_out || self.held.replace(true) {
            return Err(io::Error::other("the lock is taken"));
        }
        if self.settled_meanwhile {
            let path = PathBuf::from(SHARED);
            self.folders.borrow_mut().insert(path, "other".to_owned());
            *self.mark.borrow_mut() = Some("other".to_owned());
        }
        Ok(Held(Rc::clone(&self.held)))
    }

    fn identity(&self, path: &Path) -> io::Result<Option<String>> {
        Ok(self.folders.borrow().get(path).cloned())
    }

    fn create_new(&self, path: &Path) -> io::Result<bool> {
        self.changed();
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
        self.changed();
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
        self.changed();
        *self.mark.borrow_mut() = Some(identity.to_owned());
        Ok(())
    }
}
