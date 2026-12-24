//! Reading and steering the state.

use std::path::PathBuf;

use ip_model::{Guid, Listed, Profile};

use super::{AppState, Notice, Page, Warning, WindowRequest};
use crate::Change;

impl AppState {
    /// The page shown.
    pub fn page(&self) -> Page {
        self.page
    }

    /// Shows a page, as the menu and the notification icon do.
    pub fn go_to(&mut self, page: Page) {
        self.page = page;
    }

    /// Where the program writes its `infopanel-*.log` files, each line starting with
    /// `yyyy-MM-dd HH:mm:ss.fff zzz`.
    pub fn log_folder(&self) -> PathBuf {
        self.store.dir().root().join("logs")
    }

    /// The profiles that could be read, in the order of the list.
    pub fn known_profiles(&self) -> impl Iterator<Item = &Profile> {
        self.profiles.profiles.iter().filter_map(Listed::known)
    }

    /// The profile with this identifier.
    pub fn profile(&self, guid: &Guid) -> Option<&Profile> {
        self.known_profiles().find(|profile| profile.guid == *guid)
    }

    pub(crate) fn profile_mut(&mut self, guid: &Guid) -> Option<&mut Profile> {
        self.profiles
            .profiles
            .iter_mut()
            .find_map(|listed| match listed {
                Listed::Known(profile) if profile.guid == *guid => Some(profile),
                _ => None,
            })
    }

    /// The selected profile, the one the editor works on.
    pub fn selected(&self) -> Option<Guid> {
        self.selected
    }

    /// Selects a profile; one that is not in the list is ignored.
    pub fn select(&mut self, guid: Guid) {
        if self.profile(&guid).is_some() {
            self.selected = Some(guid);
        }
    }

    pub(crate) fn default_selection(&self) -> Option<Guid> {
        let first_active = self.known_profiles().find(|profile| profile.active);
        first_active
            .or_else(|| self.known_profiles().next())
            .map(|profile| profile.guid)
    }

    /// Shows a message for a few seconds.
    pub fn notify(&mut self, notice: Notice) {
        self.notices.push(notice);
    }

    /// Asks the user to acknowledge something, in a dialog.
    pub fn warn(&mut self, warning: Warning) {
        self.warnings.push(warning);
    }

    /// The messages the interface has not taken yet.
    pub fn pending_notices(&self) -> &[Notice] {
        &self.notices
    }

    /// The warnings the user has not acknowledged yet.
    pub fn pending_warnings(&self) -> &[Warning] {
        &self.warnings
    }

    /// The profiles whose preview is on the screen; empty on the other pages.
    pub fn wanted_previews(&self) -> &[Guid] {
        &self.wanted_previews
    }

    /// The profile whose picture the canvas shows: the program renders it at the size
    /// of the profile into [`AppState::canvas`]. `None` away from the Design page.
    pub fn wanted_canvas(&self) -> Option<Guid> {
        self.wanted_canvas
    }

    /// Brings the window back and to the front ("Open" of the notification icon).
    pub fn show_window(&mut self) {
        self.window_request = Some(WindowRequest::Show);
    }

    /// Closes for good, whatever "close to minimize" says.
    pub fn exit(&mut self) {
        self.window_request = Some(WindowRequest::Exit);
    }

    /// [`AppState::exit`] without the notice before the cleaning: what is to be saved
    /// is saved in the same round, also with the window on the screen. For the end of
    /// the session of the system, which does not wait for frames.
    pub fn leave_now(&mut self) {
        self.window_request = Some(WindowRequest::Leave);
    }

    pub(crate) fn record(&mut self, change: Change) {
        if !self.changes.contains(&change) {
            self.changes.push(change);
        }
    }

    /// What changed since the last call, for who drives the state without a window.
    pub fn take_changes(&mut self) -> Vec<Change> {
        std::mem::take(&mut self.changes)
    }
}
