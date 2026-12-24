//! What the events of a frame may hold together: either typing, or one event that closes
//! or moves (Tab, Enter, Escape, a stepping button of the keyboard, a press of the mouse).
//! The text box reads its text while it is drawn, and whoever acts on such an event before
//! or after that would take the two in the wrong order. A change of the modifiers does
//! not join what the mouse did before it: egui reads them as they are at the end of the
//! frame. A key pressed after a button of the mouse waits too: a box takes the focus in
//! the frame of the click, and the press is for it. What follows waits for the next frame.
//! Known limit: what waits is lost if the program closes, as no frame is left to give it.

use eframe::egui::{Context, Event, Key};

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

fn is_modifier(key: Key) -> bool {
    matches!(
        key,
        Key::ShiftLeft
            | Key::ShiftRight
            | Key::ControlLeft
            | Key::ControlRight
            | Key::AltLeft
            | Key::AltRight
            | Key::SuperLeft
            | Key::SuperRight
    )
}

/// Whether the modifiers are no longer what they were; losing the window clears them.
fn modifies(event: &Event) -> bool {
    match event {
        Event::ModifiersChanged(_) | Event::WindowFocused(false) => true,
        Event::Key { key, .. } => is_modifier(*key),
        _ => false,
    }
}

fn points(event: &Event) -> bool {
    matches!(event, Event::PointerMoved(_) | Event::PointerButton { .. })
}

/// Whether `next` is one more press of the stepping button `last` pressed: they add up.
fn repeats(last: Option<&Event>, next: &Event) -> bool {
    let step = |event: &Event| match event {
        Event::Key {
            key: key @ (Key::ArrowUp | Key::ArrowDown | Key::PageUp | Key::PageDown),
            pressed: true,
            ..
        } => Some(*key),
        _ => None,
    };
    step(next).is_some() && last.and_then(step) == step(next)
}

/// Whether a key was pressed; `egui-winit` says some of them as what they ask for.
fn strikes(event: &Event) -> bool {
    match event {
        Event::Copy | Event::Cut | Event::Paste(_) | Event::PasteImage(_) => true,
        Event::Key { pressed, .. } => *pressed,
        _ => false,
    }
}

/// Whether the event may change what a text box holds.
fn types(event: &Event) -> bool {
    match event {
        Event::Text(_) | Event::Paste(_) | Event::Cut | Event::Ime(_) => true,
        Event::Key { pressed, .. } => *pressed && !closes(event) && !modifies(event),
        _ => false,
    }
}

/// The events of each frame, in the order they arrived; none is lost.
fn slices(events: Vec<Event>) -> Vec<Vec<Event>> {
    let mut done = Vec::new();
    let mut slice = Vec::new();
    let (mut typed, mut closed, mut pointed, mut buttoned) = (false, false, false, false);
    for event in events {
        let apart = closed
            || (typed && closes(&event))
            || (pointed && modifies(&event))
            || (buttoned && strikes(&event));
        if apart && !repeats(slice.last(), &event) {
            done.push(std::mem::take(&mut slice));
            (typed, closed, pointed, buttoned) = (false, false, false, false);
        }
        pointed |= points(&event);
        buttoned |= matches!(event, Event::PointerButton { .. });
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

    /// Those of the events that arrived that are for later frames.
    pub(super) fn later(&self) -> &[Event] {
        &self.later
    }

    /// Notes a drawing; true if more events wait, and then asks for another frame.
    pub(super) fn drawn(&mut self, ctx: &Context) -> bool {
        self.drawn = true;
        let waiting = !self.later.is_empty();
        if waiting {
            ctx.request_repaint();
        }
        waiting
    }
}

#[cfg(test)]
mod tests;
