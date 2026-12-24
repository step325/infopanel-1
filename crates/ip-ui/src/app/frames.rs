//! What the events of a frame may hold together: either typing, or one event that closes
//! or moves (Tab, Enter, Escape, a stepping button of the keyboard, a press of the mouse).
//! The text box reads its text while it is drawn, and whoever acts on such an event before
//! or after that would take the two in the wrong order. What follows waits for the next
//! frame.

use eframe::egui::{Event, Key};

fn closes(event: &Event) -> bool {
    match event {
        Event::PointerButton { pressed, .. } => *pressed,
        Event::Key { key, pressed, .. } => {
            *pressed
                && matches!(
                    key,
                    Key::Tab
                        | Key::Enter
                        | Key::Escape
                        | Key::ArrowUp
                        | Key::ArrowDown
                        | Key::PageUp
                        | Key::PageDown
                )
        }
        _ => false,
    }
}

/// Whether the event may change what a text box holds.
fn types(event: &Event) -> bool {
    match event {
        Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_) => true,
        Event::Key { pressed, .. } => *pressed && !closes(event),
        _ => false,
    }
}

/// The events of each frame, in the order they arrived; none is lost.
fn slices(events: Vec<Event>) -> Vec<Vec<Event>> {
    let mut done = Vec::new();
    let mut slice = Vec::new();
    let (mut typed, mut closed) = (false, false);
    for event in events {
        if closed || (typed && closes(&event)) {
            done.push(std::mem::take(&mut slice));
            (typed, closed) = (false, false);
        }
        typed |= types(&event);
        closed |= closes(&event);
        slice.push(event);
    }
    done.push(slice);
    done
}

/// The events waiting for a later frame.
#[derive(Debug, Default)]
pub(super) struct Frames {
    later: Vec<Event>,
    /// How many events the last frame was given, and whether it was drawn: without a
    /// drawing, `eframe` gives them again, before the new ones.
    given: usize,
    drawn: bool,
}

impl Frames {
    /// Leaves in `events` those of the next frame.
    pub(super) fn feed(&mut self, events: &mut Vec<Event>) {
        let again = if self.drawn {
            0
        } else {
            self.given.min(events.len())
        };
        let new = events.split_off(again);
        events.append(&mut self.later);
        events.extend(new);
        let mut rest = slices(std::mem::take(events)).into_iter();
        *events = rest.next().unwrap_or_default();
        self.later = rest.flatten().collect();
        (self.given, self.drawn) = (events.len(), false);
    }

    /// Notes a drawing; true if more events wait, and another frame is needed.
    pub(super) fn drawn(&mut self) -> bool {
        self.drawn = true;
        !self.later.is_empty()
    }
}

#[cfg(test)]
mod tests;
