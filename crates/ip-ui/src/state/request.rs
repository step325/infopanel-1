//! What the interface asks the program to do, told through [`crate::Backend::request`].
//! The answer comes later, into [`super::AppState`].

use super::{AppState, PanelFamily, PluginRequest};

/// One thing asked of the program.
#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    /// Search the panels of a family; the answer is
    /// [`AppState::found_panels`] or [`AppState::discovery_failed`].
    Discover(PanelFamily),
    /// Something about the plugins.
    Plugin(PluginRequest),
    /// Read the releases of the program; the answer is [`AppState::updates_checked`].
    CheckUpdates,
}

impl AppState {
    pub(crate) fn ask(&mut self, request: Request) {
        self.requests.push(request);
    }

    /// What was asked since the last call, for who drives the state without a window.
    pub fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }
}
