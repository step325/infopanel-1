//! A copy taken out of a session, which any thread can write.

use ip_model::{DisplayItems, Guid};
use ip_store::{DataDir, Store};

use crate::EditorError;

/// The items of a profile as they were when its automatic copy became due.
#[derive(Debug)]
pub struct AutosaveJob {
    pub(super) profile: Guid,
    pub(super) document: DisplayItems,
    pub(super) revision: u64,
}

impl AutosaveJob {
    /// The profile it belongs to.
    pub fn profile(&self) -> Guid {
        self.profile
    }

    /// Writes the copy, as safely as the file of the profile. It waits for the disk.
    pub fn write(&self, store: &Store) -> Result<(), EditorError> {
        // The same place as `DataDir::autosave_items`.
        let copies = Store::new(DataDir::new(store.dir().root().join("autosave")));
        copies.save_items(&self.profile, &self.document)?;
        Ok(())
    }
}
