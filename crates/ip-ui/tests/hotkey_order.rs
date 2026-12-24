//! Each press of the system goes to the round of the event `egui` has for it, so that a
//! press before a click stays with the box that had the focus. Nearest:
//! `a_press_after_a_click_belongs_to_the_box_clicked` (`hotkey_batches.rs`), with the
//! click first; these put presses before it and need several of them in one batch.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Event, Key, Modifiers, accesskit::Role};
use ip_model::Shortcut;

const MULTIPLY: u8 = 0x6A;

fn combination(modifiers: &str, key: &str) -> Shortcut {
    Shortcut {
        modifiers: modifiers.to_owned(),
        key: key.to_owned(),
    }
}

/// Start with the focus, after the system has told a press: what `egui` says of the
/// keyboard is not heard any more.
fn on_start(dir: &TempDir) -> Ui {
    let mut ui = stopwatch(dir);
    focus(&mut ui, "Start");
    tell(&mut ui, pressed(0x75, ctrl_alt()));
    ui.run();
    assert_eq!(saved(&ui)[0], combination("Alt Control", "F6"));
    ui
}

fn click_stop(ui: &Ui) -> Vec<Event> {
    click_on(ui, Role::TextInput, "Stop")
}

#[test]
fn a_press_before_a_click_stays_with_the_box_that_had_the_focus() {
    let dir = TempDir::new();
    let mut ui = on_start(&dir);
    let mut events = chord(ctrl_alt(), Key::K).to_vec();
    events.extend(click_stop(&ui));
    tell(&mut ui, pressed(0x4B, ctrl_alt()));
    same_frame(&mut ui, events);
    let k = combination("Alt Control", "K");
    assert_eq!(saved(&ui), [k, Shortcut::default()]);
}

#[test]
fn a_press_on_each_side_of_a_click_goes_to_its_box() {
    let dir = TempDir::new();
    let mut ui = on_start(&dir);
    let mut events = chord(ctrl_alt(), Key::K).to_vec();
    events.extend(click_stop(&ui));
    events.extend(chord(ctrl_alt(), Key::J));
    tell(&mut ui, pressed(0x4B, ctrl_alt()));
    tell(&mut ui, pressed(0x4A, ctrl_alt()));
    same_frame(&mut ui, events);
    let [k, j] = ["K", "J"].map(|name| combination("Alt Control", name));
    assert_eq!(saved(&ui), [k, j]);
}

/// The multiply key of the keypad: `egui` has no event for it.
#[test]
fn a_press_egui_does_not_tell_goes_with_the_one_after_it() {
    let dir = TempDir::new();
    let mut ui = on_start(&dir);
    let mut events = chord(ctrl_alt(), Key::K).to_vec();
    events.extend(click_stop(&ui));
    // A round after the one of the click: a press left behind would reach Stop.
    events.push(Event::ModifiersChanged(Modifiers::CTRL));
    tell(&mut ui, pressed(MULTIPLY, ctrl_alt()));
    tell(&mut ui, pressed(0x4B, ctrl_alt()));
    same_frame(&mut ui, events);
    let k = combination("Alt Control", "K");
    assert_eq!(saved(&ui), [k, Shortcut::default()]);
}

#[test]
fn a_press_egui_does_not_tell_after_the_last_one_it_tells_is_not_lost() {
    let dir = TempDir::new();
    let mut ui = on_start(&dir);
    tell(&mut ui, pressed(0x4B, ctrl_alt()));
    tell(&mut ui, pressed(MULTIPLY, ctrl_alt()));
    same_frame(&mut ui, chord(ctrl_alt(), Key::K).to_vec());
    let multiply = combination("Alt Control", "Multiply");
    assert_eq!(saved(&ui), [multiply, Shortcut::default()]);
}

/// What `egui-winit` says of a press whose code is not that of the name it gives.
#[test]
fn keypad_and_clipboard_presses_are_matched_too() {
    let ctrl = Modifiers::CTRL;
    let shift = Modifiers::SHIFT;
    let said = |key| key_event(ctrl_alt(), key, key);
    let paste = || Event::Paste("x".to_owned());
    let cases = [
        (0x61, ctrl_alt(), said(Key::Num1), "Alt Control", "NumPad1"),
        (0x6B, ctrl_alt(), said(Key::Plus), "Alt Control", "Add"),
        (
            0x6D,
            ctrl_alt(),
            said(Key::Minus),
            "Alt Control",
            "Subtract",
        ),
        (0x6E, ctrl_alt(), said(Key::Comma), "Alt Control", "Decimal"),
        (0x6F, ctrl_alt(), said(Key::Slash), "Alt Control", "Divide"),
        (0x43, ctrl, Event::Copy, "Control", "C"),
        (0x2D, ctrl, Event::Copy, "Control", "Insert"),
        (0x58, ctrl, Event::Cut, "Control", "X"),
        (0x2E, shift, Event::Cut, "Shift", "Delete"),
        (0x56, ctrl, paste(), "Control", "V"),
        (0x2D, shift, paste(), "Shift", "Insert"),
    ];
    for (code, held, event, modifiers, name) in cases {
        let dir = TempDir::new();
        let mut ui = on_start(&dir);
        let mut events = vec![event];
        events.extend(click_stop(&ui));
        tell(&mut ui, pressed(code, held));
        same_frame(&mut ui, events);
        let expected = [combination(modifiers, name), Shortcut::default()];
        assert_eq!(saved(&ui), expected, "{code:#x}");
    }
}

/// The `è` of an Italian keyboard: `egui` names it by where it is on a US one.
const OEM_1: u8 = 0xBA;

fn e_grave() -> [Event; 2] {
    let at = Key::OpenBracket;
    [
        Event::ModifiersChanged(ctrl_alt()),
        key_event(ctrl_alt(), at, at),
    ]
}

#[test]
fn a_press_whose_name_has_another_code_stays_with_its_box() {
    let dir = TempDir::new();
    let mut ui = on_start(&dir);
    let mut events = e_grave().to_vec();
    events.extend(click_stop(&ui));
    events.push(Event::ModifiersChanged(Modifiers::NONE));
    tell(&mut ui, pressed(OEM_1, ctrl_alt()));
    same_frame(&mut ui, events);
    let e = combination("Alt Control", "Oem1");
    assert_eq!(saved(&ui), [e, Shortcut::default()]);
}

#[test]
fn a_press_named_otherwise_leaves_the_next_one_to_its_event() {
    let dir = TempDir::new();
    let mut ui = on_start(&dir);
    let mut events = e_grave().to_vec();
    events.extend(click_stop(&ui));
    events.extend(chord(ctrl_alt(), Key::J));
    tell(&mut ui, pressed(OEM_1, ctrl_alt()));
    tell(&mut ui, pressed(0x4A, ctrl_alt()));
    same_frame(&mut ui, events);
    let expected = ["Oem1", "J"].map(|name| combination("Alt Control", name));
    assert_eq!(saved(&ui), expected);
}

/// The system queues no repeat: that of `egui` must not take the press after it.
#[test]
fn a_repeat_of_egui_takes_no_press() {
    let dir = TempDir::new();
    let mut ui = on_start(&dir);
    tell(&mut ui, pressed(0x4B, ctrl_alt()));
    let down = key_event(ctrl_alt(), Key::K, Key::K);
    same_frame(&mut ui, vec![down.clone()]);
    let mut up = down.clone();
    if let Event::Key { pressed, .. } = &mut up {
        *pressed = false;
    }
    let held = Modifiers::CTRL | Modifiers::SHIFT;
    let mut events = vec![down, up];
    events.extend(click_stop(&ui));
    events.extend(chord(held, Key::K));
    tell(&mut ui, pressed(0x4B, held));
    same_frame(&mut ui, events);
    let first = combination("Alt Control", "K");
    let second = combination("Control Shift", "K");
    assert_eq!(saved(&ui), [first, second]);
}
