//! What a round of drawing is to the capture boxes: which presses of the system are its
//! own, and whether one of the boxes listens.
//!
//! The queue of the system is full from the first round of a batch of events, while the
//! hook of the window gives those of `egui` to several rounds. A press goes to the round
//! that has the event `egui` tells for it, so that it stays with the box that had the
//! focus then.
//!
//! Known limit: a press `egui` tells nothing of (keys without an event, and Alt+F4,
//! Alt+Space and F10 kept by the hook) followed by a click on another box in the same batch
//! may go to the box clicked or be lost: it takes a frozen interface (about 100 ms) or
//! gestures almost at once. A press between the button going down and up is lost.

use std::collections::VecDeque;
use std::sync::atomic::Ordering;

use eframe::egui::Event;

use super::names::name_of;
use super::virtual_codes::name_of_code;
use crate::pages::Screen;
use crate::{AppState, Backend, PressedKey};

const C: u8 = 0x43;
const V: u8 = 0x56;
const X: u8 = 0x58;
const INSERT: u8 = 0x2D;
const DELETE: u8 = 0x2E;
/// `VK_NUMPAD0`.
const NUMPAD: u8 = 0x60;
const DIGITS: [&str; 10] = ["D0", "D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8", "D9"];

/// The presses of the system not yet given to a box.
#[derive(Debug, Default)]
pub(crate) struct Presses {
    /// Those waiting for the round of their event.
    queue: VecDeque<PressedKey>,
    /// Those of this round: a box takes them, or they are for none.
    pub(super) round: Vec<PressedKey>,
    /// The system has told a press: what `egui` says of the keyboard is not heard again.
    pub(super) system_tells: bool,
}

/// Whether `egui` gives the key of the keypad with this code under this name, that of
/// the main keyboard.
fn on_the_keypad(code: u8, name: &str) -> bool {
    let digit = code.checked_sub(NUMPAD).map(usize::from);
    match code {
        0x6B => name == "OemPlus",
        0x6D => name == "OemMinus",
        // The decimal separator is a comma or a period, as the country has it.
        0x6E => name == "OemPeriod" || name == "OemComma",
        0x6F => name == "Oem2",
        _ => digit.and_then(|at| DIGITS.get(at)) == Some(&name),
    }
}

/// Whether the event is what `egui` says of a press of the key with this code. The events
/// of the clipboard stand for C, X and V, or for Insert and Delete. A repeat is no press:
/// the system queues none.
fn is_press_of(event: &Event, code: u8) -> bool {
    match event {
        Event::Key {
            key,
            physical_key,
            pressed: true,
            repeat: false,
            ..
        } => name_of(*key, *physical_key)
            .is_some_and(|name| name_of_code(code) == Some(name) || on_the_keypad(code, name)),
        Event::Copy => [C, INSERT].contains(&code),
        Event::Cut => [X, DELETE].contains(&code),
        Event::Paste(_) | Event::PasteImage(_) => [V, INSERT].contains(&code),
        _ => false,
    }
}

/// Whether the event tells a new press of a key that has a name, so no modifier. Its
/// code may still be another one: the name of a sign is that of its place on a US keyboard.
fn is_named_press(event: &Event) -> bool {
    matches!(
        event,
        Event::Key { key, physical_key, pressed: true, repeat: false, .. }
            if name_of(*key, *physical_key).is_some()
    )
}

/// The oldest press that none of these events has the code of.
fn unclaimed<'a>(
    queue: &VecDeque<PressedKey>,
    events: impl Iterator<Item = &'a Event>,
) -> Option<usize> {
    let mut claimed = vec![false; queue.len()];
    for event in events {
        let mut free = queue.iter().zip(claimed.iter_mut()).filter(|(_, c)| !**c);
        if let Some((_, taken)) = free.find(|(p, _)| is_press_of(event, p.code)) {
            *taken = true;
        }
    }
    claimed.iter().position(|taken| !taken)
}

impl Presses {
    /// The presses of the round with `events`, `later` being those of the batch that wait
    /// for the next rounds: for each event, those up to its own, or, where no code is
    /// that of its name, the oldest no other event claims. What `egui` does not tell goes
    /// with the next one it does, or else with the last round of the batch.
    fn gather(&mut self, backend: &mut dyn Backend, events: &[Event], later: &[Event]) {
        self.queue
            .extend(std::iter::from_fn(|| backend.take_pressed_key()));
        self.round.clear();
        for (at, event) in events.iter().enumerate() {
            let own = self.queue.iter().position(|p| is_press_of(event, p.code));
            if let Some(own) = own {
                self.round.extend(self.queue.drain(..=own));
            } else if is_named_press(event) {
                let following = events.iter().skip(at + 1).chain(later);
                let free = unclaimed(&self.queue, following);
                self.round.extend(free.and_then(|at| self.queue.remove(at)));
            }
        }
        if later.is_empty() {
            self.round.extend(self.queue.drain(..));
        }
        self.system_tells |= !self.round.is_empty();
    }
}

/// Nothing is on the screen: no box listens.
pub(crate) fn stop_listening(state: &AppState) {
    state.listening.store(false, Ordering::SeqCst);
}

/// Before the boxes are drawn: none listens until one says so, and the presses of the
/// round are set apart.
pub(crate) fn begin_round(screen: &mut Screen<'_>, events: &[Event], later: &[Event]) {
    stop_listening(screen.state);
    screen.view.presses.gather(screen.backend, events, later);
}
