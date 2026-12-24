//! Opening, the explicit save and going back to the file.

use std::path::PathBuf;

use ip_model::{DisplayItems, Guid, Profile, Profiles};
use ip_store::{Loaded, Store};

use crate::EditorError;
use crate::history::History;
use crate::session::EditSession;

/// What opening a profile found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opened {
    /// Its file.
    Read,
    /// No file yet: an empty list.
    Empty,
    /// The backup, in the place of a damaged or missing file: the user has to be told.
    Restored {
        /// Where the damaged file went.
        damaged: Option<PathBuf>,
    },
}

fn read(store: &Store, profile: &Guid) -> Result<(DisplayItems, Opened), EditorError> {
    Ok(match store.load_items(profile)? {
        Loaded::Read(list) => (list, Opened::Read),
        Loaded::Missing => (DisplayItems::default(), Opened::Empty),
        Loaded::Restored { value, damaged } => (value, Opened::Restored { damaged }),
        Loaded::Damaged { aside, .. } => return Err(EditorError::Damaged(aside)),
    })
}

impl EditSession {
    /// Opens the items of a profile. A damaged file is an error, never an empty list:
    /// [`EditSession::new`] starts one if the user chooses to.
    pub fn open(store: &Store, profile: Profile) -> Result<(Self, Opened), EditorError> {
        let (list, opened) = read(store, &profile.guid)?;
        let mut session = Self::new(profile, list);
        if matches!(opened, Opened::Restored { .. }) {
            session.keep_copy(store);
        }
        Ok((session, opened))
    }

    /// Takes a list from a file in the place of the present one, without history.
    pub(crate) fn replace_list(&mut self, mut list: DisplayItems) {
        list.normalize();
        self.format = list.format;
        self.tree = self.grown(list.items);
        self.history = History::default();
        self.under_way = None;
        self.clear_selection();
        self.touch();
    }

    /// Saves the list of profiles and the items, as the "Save" button does, and drops
    /// the automatic copy, unless it may be one nobody has looked at: that one stays and
    /// is offered another time. The history stays.
    pub fn save(&mut self, store: &Store, profiles: &Profiles) -> Result<(), EditorError> {
        store.save_profiles(profiles)?;
        store.save_items(&self.profile.guid, &self.document())?;
        self.settle();
        if self.autosave.unexamined {
            // The file is now newer than any copy it could not be compared with.
            self.autosave.unanswered = false;
            self.offer_again();
            return Ok(());
        }
        self.discard_autosave(store)
    }

    /// Goes back to the file, forgetting the history and the automatic copy.
    ///
    /// On [`Opened::Restored`], here or on opening, what was read is older than what had
    /// been saved, so the copy is kept and offered again, however many times the file is
    /// read, until it is restored or discarded or the list is saved: the interface has
    /// to tell the user and ask [`EditSession::offers_restore`] before anything else is
    /// changed.
    pub fn reload(&mut self, store: &Store) -> Result<Opened, EditorError> {
        let (list, opened) = read(store, &self.profile.guid)?;
        self.replace_list(list);
        self.settle();
        if matches!(opened, Opened::Restored { .. }) {
            self.keep_copy(store);
        }
        if self.autosave.unanswered || self.autosave.unexamined {
            self.offer_again();
        } else {
            self.discard_autosave(store)?;
        }
        Ok(opened)
    }
}
