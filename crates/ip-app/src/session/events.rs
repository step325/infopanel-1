//! What the program hears, and how the windows tell it.

use std::sync::mpsc::Sender;

use ip_model::Guid;
use ip_overlay::{Listener, OverlayEvent, Response};

/// What the program hears while it runs.
#[derive(Debug)]
pub enum Event {
    /// Time to end: the console is being closed, or Ctrl+C.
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

/// Hands what the windows say to the main thread, which the window thread does not wait
/// for. The mouse and the keyboard are for the editor, which is not there yet.
pub(crate) struct Forward(pub(crate) Sender<Event>);

impl Listener for Forward {
    fn event(&mut self, profile: Guid, event: &OverlayEvent) -> Response {
        if !matches!(event, OverlayEvent::Pointer(_) | OverlayEvent::Key(_)) {
            let event = event.clone();
            // The main thread is gone only when the program ends.
            let _ = self.0.send(Event::Overlay { profile, event });
        }
        Response::Pass
    }
}
