//! What a round of drawing is to the capture boxes: which presses of the system are its
//! own, and whether one of the boxes listens.
//!
//! The queue of the system is full from the first round of a batch of events, while the
//! hook of the window gives those of `egui` to several rounds. A press goes to the round
//! that has the event `egui` tells for it, so that it stays with the box that had the
//! focus then.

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
/// of the clipboard stand for C, X and V, or for Insert and Delete.
fn is_press_of(event: &Event, code: u8) -> bool {
    match event {
        Event::Key {
            key,
            physical_key,
            pressed: true,
            ..
        } => name_of(*key, *physical_key)
            .is_some_and(|name| name_of_code(code) == Some(name) || on_the_keypad(code, name)),
        Event::Copy => [C, INSERT].contains(&code),
        Event::Cut => [X, DELETE].contains(&code),
        Event::Paste(_) | Event::PasteImage(_) => [V, INSERT].contains(&code),
        _ => false,
    }
}

impl Presses {
    /// The presses of a round with these events: for each, those up to its own. What
    /// `egui` does not tell goes with the next one it does, or else with the last round
    /// of the batch (`batch_ends`).
    fn gather(&mut self, backend: &mut dyn Backend, events: &[Event], batch_ends: bool) {
        self.queue
            .extend(std::iter::from_fn(|| backend.take_pressed_key()));
        self.round.clear();
        for event in events {
            let own = self.queue.iter().position(|p| is_press_of(event, p.code));
            if let Some(at) = own {
                self.round.extend(self.queue.drain(..=at));
            }
        }
        if batch_ends {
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
pub(crate) fn begin_round(screen: &mut Screen<'_>, events: &[Event], batch_ends: bool) {
    stop_listening(screen.state);
    screen
        .view
        .presses
        .gather(screen.backend, events, batch_ends);
}
