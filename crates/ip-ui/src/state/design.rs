//! What the Design page does to the sessions and to the files of the items.

use ip_editor::{EditSession, Opened};
use ip_model::{DisplayItems, Guid, Profile};

use crate::text::dialogs;
use crate::{AppState, Change, UiError, Warning};

impl AppState {
    fn restored(&mut self, opened: Opened) {
        if let Opened::Restored { damaged } = opened {
            let file = dialogs::ITEMS_FILE.to_owned();
            self.warn(Warning::Restored { file, damaged });
        }
    }

    /// Makes sure the profile has its session, telling the user if a backup was read.
    pub(crate) fn open_session(&mut self, guid: Guid) -> Result<(), UiError> {
        if self.sessions.contains_key(&guid) {
            return Ok(());
        }
        let profile = self.profile(&guid).ok_or(UiError::NoSuchProfile)?;
        let (session, opened) = EditSession::open(&self.store, profile.clone())?;
        self.sessions.insert(guid, session);
        if let Some(at) = self.store.items_modified(&guid) {
            self.note_saved(guid, at, false);
        }
        self.restored(opened);
        Ok(())
    }

    /// Makes sure a profile has its session, for a change made outside the Design page,
    /// on its overlay window. A copy left behind is not written over until the page has
    /// asked about it.
    pub fn open_for_overlay(&mut self, guid: Guid) -> Result<(), UiError> {
        if self.sessions.contains_key(&guid) {
            return Ok(());
        }
        self.open_session(guid)?;
        if let Some(session) = self.sessions.get_mut(&guid) {
            session.guard_copy(&self.store);
        }
        Ok(())
    }

    /// A session with no items, for a profile whose file is damaged and that the user
    /// chooses to start again.
    pub(crate) fn start_empty_session(&mut self, guid: Guid) {
        if let Some(profile) = self.profile(&guid).cloned() {
            let session = EditSession::new(profile, DisplayItems::default());
            self.sessions.insert(guid, session);
            self.record(Change::Items(guid));
        }
    }

    /// The "Reload" button: the items as the file holds them.
    pub(crate) fn reload_items(&mut self, guid: Guid) -> Result<(), UiError> {
        self.settle_autosave();
        let session = self.sessions.get_mut(&guid);
        let opened = session.ok_or(UiError::NoSuchProfile)?.reload(&self.store)?;
        self.restored(opened);
        Ok(())
    }

    /// Takes the properties of a profile as edited, without saving them: also for the
    /// program, when the user moves or resizes its overlay.
    pub fn apply_profile(&mut self, profile: Profile) {
        let guid = profile.guid;
        if let Some(session) = self.sessions.get_mut(&guid) {
            session.set_profile(profile.clone());
        }
        if let Some(stored) = self.profile_mut(&guid) {
            *stored = profile;
            self.record(Change::Profile(guid));
        }
    }
}
