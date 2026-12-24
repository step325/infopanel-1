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
        Ok((Self::new(profile, list), opened))
    }

    /// Takes a list from a file in the place of the present one, without history.
    pub(crate) fn replace_list(&mut self, mut list: DisplayItems) {
        list.normalize();
        self.format = list.format;
        self.tree = self.grown(list.items);
        self.history = History::default();
        self.drag_origin = None;
        self.clear_selection();
        self.touch();
    }

    /// Saves the list of profiles and the items, as the "Save" button does, and drops
    /// the automatic copy. The history stays.
    pub fn save(&mut self, store: &Store, profiles: &Profiles) -> Result<(), EditorError> {
        store.save_profiles(profiles)?;
        store.save_items(&self.profile.guid, &self.document())?;
        self.settle();
        self.discard_autosave(store)
    }

    /// Goes back to the file, forgetting the history and the automatic copy.
    pub fn reload(&mut self, store: &Store) -> Result<(), EditorError> {
        let (list, _) = read(store, &self.profile.guid)?;
        self.replace_list(list);
        self.settle();
        self.discard_autosave(store)
    }
}
