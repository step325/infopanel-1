//! What the program hears, and how the windows tell it.

use std::sync::mpsc::Sender;

use ip_model::Guid;
use ip_overlay::{Button, Listener, OverlayEvent, PointerAction, PointerEvent, Response};
use ip_platform::SystemEvent;

use super::grip::Grip;
use crate::mail::Mail;

/// What the program hears while it runs.
#[derive(Debug)]
pub enum Event {
    /// Time to end: the console is being closed, Ctrl+C, or a window that has no other
    /// meaning was asked to close (`taskkill` without `/F`).
    Quit,
    /// Another start asks for the windows; the sender is told once they are shown.
    Show(Sender<()>),
    /// Something the system thread heard.
    System {
        /// What.
        event: SystemEvent,
        /// For what Windows waits for: told once the program has done it.
        done: Option<Sender<()>>,
    },
    /// Something happened on the window of a profile.
    Overlay {
        /// Whose window.
        profile: Guid,
        /// What happened.
        event: OverlayEvent,
        /// A left press that the window thread answered by keeping the window still:
        /// the selected elements follow the pointer.
        held: bool,
    },
}

/// Hands what the windows say to the interface thread, which the window thread does not
/// wait for.
pub(crate) struct Forward {
    mail: Mail,
    grip: Grip,
    /// The window whose selected elements are being dragged: only its movements are
    /// told, so that a pointer that just passes over a window wakes nobody.
    dragging: Option<Guid>,
}

impl Forward {
    pub(crate) fn new(mail: Mail, grip: Grip) -> Self {
        Self {
            mail,
            grip,
            dragging: None,
        }
    }

    /// Whether the mouse is worth telling, and whether it takes the elements.
    fn pointer(&mut self, profile: Guid, pointer: &PointerEvent) -> Option<bool> {
        match pointer.action {
            PointerAction::Down(Button::Left) => {
                let held = self.grip.holds(profile, pointer.at);
                self.dragging = held.then_some(profile);
                Some(held)
            }
            PointerAction::Down(_) => Some(false),
            PointerAction::Move => (self.dragging == Some(profile)).then_some(false),
            PointerAction::Up(_) | PointerAction::Lost => {
                self.dragging = None;
                Some(false)
            }
        }
    }
}

impl Listener for Forward {
    fn event(&mut self, profile: Guid, event: &OverlayEvent) -> Response {
        let held = match event {
            OverlayEvent::Pointer(pointer) => match self.pointer(profile, pointer) {
                Some(held) => held,
                None => return Response::Pass,
            },
            _ => false,
        };
        let event = event.clone();
        // Nobody listens only when the program ends.
        let _ = self.mail.send(Event::Overlay {
            profile,
            event,
            held,
        });
        if held {
            Response::Consumed
        } else {
            Response::Pass
        }
    }

    fn close_requested(&mut self) {
        let _ = self.mail.send(Event::Quit);
    }
}

#[cfg(test)]
mod tests;
