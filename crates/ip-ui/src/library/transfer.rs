//! Bringing profiles in and out, and the cleanup the user has to allow.

use std::path::{Path, PathBuf};

use ip_model::{Guid, Listed};

use crate::{AppState, Change, UiError};

impl AppState {
    /// Imports an `.infopanel` archive as a new profile, saves the list and selects it.
    pub fn import_profile(&mut self, archive: &Path) -> Result<Guid, UiError> {
        let mut profile = self.store.import(archive)?.profile;
        profile.normalize();
        let guid = profile.guid;
        self.commit(|list| list.push(Listed::Known(profile)))?;
        self.selected = Some(guid);
        self.record(Change::Imported(guid));
        Ok(guid)
    }

    /// Writes the profile as saved on disk into an archive in `folder`.
    pub fn export_profile(&mut self, guid: Guid, folder: &Path) -> Result<PathBuf, UiError> {
        let profile = self.profile(&guid).ok_or(UiError::NoSuchProfile)?;
        Ok(self.store.export(profile, folder)?)
    }

    /// Once the user has been told: the damaged copies of the list of profiles go to the
    /// trash and the cleanup works again.
    pub fn dismiss_damaged_list(&mut self) -> Result<(), UiError> {
        self.store.dismiss_damaged_list()?;
        Ok(())
    }
}
