//! What the program hears, and how the windows tell it.

use std::sync::mpsc::Sender;

use ip_model::Guid;
use ip_overlay::{Listener, OverlayEvent, Response};

use crate::mail::Mail;

/// What the program hears while it runs.
#[derive(Debug)]
pub enum Event {
    /// Time to end: the console is being closed, Ctrl+C, or a window that has no other
    /// meaning was asked to close (`taskkill` without `/F`).
    Quit,
    /// Another start asks for the windows; the sender is told once they are shown.
    Show(Sender<()>),
    /// Something happened on the window of a profile.
    Overlay {
        /// Whose window.
        profile: Guid,
        /// What happened.
        event: OverlayEvent,
    },
}

/// Hands what the windows say to the interface thread, which the window thread does not
/// wait for. The mouse and the keyboard of the overlays are for the editor, which does
/// not take them yet.
pub(crate) struct Forward(pub(crate) Mail);

impl Listener for Forward {
    fn event(&mut self, profile: Guid, event: &OverlayEvent) -> Response {
        if !matches!(event, OverlayEvent::Pointer(_) | OverlayEvent::Key(_)) {
            let event = event.clone();
            // Nobody listens only when the program ends.
            let _ = self.0.send(Event::Overlay { profile, event });
        }
        Response::Pass
    }

    fn close_requested(&mut self) {
        let _ = self.0.send(Event::Quit);
    }
}
