//! The combination in the events of `egui`.

use eframe::egui::{Event, Modifiers};

use super::names::name_of;

/// A combination as far as `egui` tells it: what was held and the name of the rest.
pub(super) type Chord = (Modifiers, &'static str);

/// `egui-winit` turns Ctrl+C, X and V, and on Windows Ctrl+Insert, Shift+Insert and
/// Shift+Delete with anything else held, into events of the clipboard. C, X and V make
/// one with Ctrl alone, so with Alt or Shift it was the other one. Ctrl+Insert alone
/// cannot be told from Ctrl+C here.
fn of_clipboard(event: &Event, held: Modifiers) -> Option<Chord> {
    let (letter, other) = match event {
        Event::Copy => ("C", "Insert"),
        Event::Cut => ("X", "Delete"),
        Event::Paste(_) | Event::PasteImage(_) => ("V", "Insert"),
        _ => return None,
    };
    let mut held = held;
    if held.alt || held.shift {
        return Some((held, other));
    }
    held.ctrl = true;
    Some((held, letter))
}

/// The combination an event is the press of, if it is one.
pub(super) fn chord(event: &Event, held: Modifiers) -> Option<Chord> {
    if let Event::Key {
        key,
        physical_key,
        pressed: true,
        modifiers,
        ..
    } = event
    {
        return name_of(*key, *physical_key).map(|name| (*modifiers, name));
    }
    of_clipboard(event, held)
}
