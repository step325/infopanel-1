//! What the interface knows of the global hotkeys beyond the settings.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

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
    /// True while a capture box has the focus and waits for a combination. It is kept
    /// by the interface and read by the hook of the program, which is made before
    /// [`crate::run`] takes the state: see there.
    pub fn hotkey_listening(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.listening)
    }

    /// Whether the user has saved a combination that no registration has answered for:
    /// the program registers again even if nothing else of the hotkeys has changed, as
    /// the combination may have been freed meanwhile.
    pub fn hotkey_awaiting_answer(&self) -> bool {
        self.hotkeys.saved.is_some()
    }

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
