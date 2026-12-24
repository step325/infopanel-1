//! What the interface knows of the global hotkeys beyond the settings.

use ip_model::Shortcut;

use super::{AppState, Notice};
use crate::hotkeys::{display, meaning};
use crate::text::hotkeys as text;

/// The answers of the system about the hotkeys.
#[derive(Debug, Default)]
pub(crate) struct Hotkeys {
    /// Saved by the user and not yet answered for.
    pub saved: Option<Shortcut>,
    /// Refused at the last registration.
    failed: Vec<Shortcut>,
}

impl Hotkeys {
    pub(crate) fn refused(&self, shortcut: &Shortcut) -> bool {
        let wanted = meaning(shortcut);
        self.failed.iter().any(|failed| meaning(failed) == wanted)
    }
}

impl AppState {
    /// The program registers the hotkeys again after each [`crate::Change::Settings`] and
    /// says here which combinations the system refused. The one the user has just saved
    /// is warned about.
    pub fn hotkeys_registered(&mut self, failed: &[Shortcut]) {
        self.hotkeys.failed = failed.to_vec();
        let saved = self.hotkeys.saved.take();
        if let Some(saved) = saved.filter(|saved| self.hotkeys.refused(saved)) {
            let message = text::not_registered(&display(&saved));
            self.notify(Notice::error(text::WARNING, message));
        }
    }
}
