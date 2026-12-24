//! A copy taken out of a session, which any thread can write.

use ip_model::{DisplayItems, Guid};
use ip_store::Store;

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
        store.save_autosave(&self.profile, &self.document)?;
        Ok(())
    }
}
