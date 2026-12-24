//! Which name a capture box saves: WPF reads the virtual-key code of the layout in use
//! (`UsbPanelsPage.xaml.cs:337-356`), `egui` says less. Nearest:
//! `the_clipboard_chords_and_the_windows_key_are_captured` (`panel_hotkeys.rs`), which
//! sends one clipboard event and nothing that moves with the layout.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::sync::Arc;

use common::*;
use eframe::egui::{ColorImage, Event, Key, Modifiers, ViewportCommand, ViewportId};

/// What `egui-winit` says while Ctrl is held on Windows.
const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

fn with(shift: bool, alt: bool) -> Modifiers {
    Modifiers { shift, alt, ..CTRL }
}

#[test]
fn a_box_takes_ctrl_q_and_the_window_stays() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    let held = with(false, true);
    let pressed = key_event(held, Key::Q, Key::Q);
    ui.input_mut().events = vec![Event::ModifiersChanged(held), pressed];
    ui.step();
    let commands = &ui.output().viewport_output[&ViewportId::ROOT].commands;
    assert!(!commands.contains(&ViewportCommand::Close), "{commands:?}");
    ui.run();
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+Q");
}

/// The expected names are the codes of those layouts (deduced, not observed):
/// `VK_OEM_MINUS`, `VK_OEM_PLUS` and `VK_OEM_COMMA` are the same in every country.
#[test]
fn punctuation_follows_the_layout_and_digits_their_place() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    let cases = [
        // Italian "-" and "+", French ",".
        (Key::Minus, Key::Slash, "OemMinus"),
        (Key::Plus, Key::CloseBracket, "OemPlus"),
        (Key::Comma, Key::M, "OemComma"),
        // French "-" is on the digit 6, and Shift turns a US 1 into "!".
        (Key::Minus, Key::Num6, "D6"),
        (Key::Exclamationmark, Key::Num1, "D1"),
    ];
    for (logical, physical, name) in cases {
        focus(&mut ui, "Hotkey");
        let held = with(false, true);
        strike(&mut ui, held, vec![key_event(held, logical, physical)]);
        assert_eq!(captured(&ui, "Hotkey"), format!("Ctrl+Alt+{name}"));
    }
}

/// `egui-winit` turns these into clipboard events on Windows.
#[test]
fn insert_and_delete_behind_the_clipboard_are_told_apart() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    let image = Arc::new(ColorImage::default());
    let cases = [
        (with(true, false), Event::Copy, "Ctrl+Shift+Insert"),
        (with(false, true), Event::Copy, "Ctrl+Alt+Insert"),
        (with(true, false), Event::Cut, "Ctrl+Shift+Delete"),
        (with(false, true), Event::Cut, "Ctrl+Alt+Delete"),
        (CTRL, Event::Cut, "Ctrl+X"),
        (CTRL, Event::Paste("text".to_owned()), "Ctrl+V"),
        (CTRL, Event::PasteImage(image), "Ctrl+V"),
        (
            Modifiers::SHIFT,
            Event::Paste("t".to_owned()),
            "Shift+Insert",
        ),
    ];
    for (held, event, expected) in cases {
        focus(&mut ui, "Hotkey");
        strike(&mut ui, held, vec![event]);
        assert_eq!(captured(&ui, "Hotkey"), expected);
    }
}

const KEYPAD_NOTE: &str = "numeric keypad";

/// Focuses the box, then gives one frame in which the program tells `code`.
fn told_code(ui: &mut Ui, held: Modifiers, code: u8, events: Vec<Event>) {
    focus(ui, "Hotkey");
    ui.state_mut().backend_mut().pressed = Some(code);
    strike(ui, held, events);
}

/// Codes and names are those of `KeyInterop`, observed by `tools/oracle/virtual-codes`.
#[test]
fn the_code_the_program_tells_wins_over_what_egui_says() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    let held = with(false, true);
    let of = |logical, physical| vec![key_event(held, logical, physical)];
    let cases = [
        // The keypad, which `egui-winit` merges with the main keyboard.
        (0x61, of(Key::Num1, Key::Num1), "NumPad1"),
        (0x6B, of(Key::Plus, Key::Plus), "Add"),
        // No event at all: the multiply key, or Ctrl+V over an empty clipboard.
        (0x6A, Vec::new(), "Multiply"),
        (0x56, Vec::new(), "V"),
        // Ctrl+Insert comes as a copy, as Ctrl+C does.
        (0x2D, vec![Event::Copy], "Insert"),
        // The key left of 1 on an Italian keyboard is at the place of the US backtick.
        (0xDC, of(Key::Backtick, Key::Backtick), "Oem5"),
    ];
    for (code, events, name) in cases {
        told_code(&mut ui, held, code, events);
        assert_eq!(captured(&ui, "Hotkey"), format!("Ctrl+Alt+{name}"));
        assert!(!says(&ui, KEYPAD_NOTE), "{name}");
    }
}

#[test]
fn a_modifier_or_an_older_code_captures_nothing() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    // Pressed before the box had the focus.
    ui.state_mut().backend_mut().pressed = Some(0x41);
    focus(&mut ui, "Hotkey");
    assert_eq!(captured(&ui, "Hotkey"), "Press a key combo...");
    // `VK_CONTROL` alone, as the original ignores the modifier keys.
    ui.state_mut().backend_mut().pressed = Some(0x11);
    strike(&mut ui, CTRL, Vec::new());
    assert_eq!(captured(&ui, "Hotkey"), "Press a key combo...");
}

#[test]
fn a_name_guessed_for_a_key_of_the_keypad_says_so() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    for (pressed, shown) in [(Key::A, false), (Key::Num1, true)] {
        focus(&mut ui, "Hotkey");
        let held = with(false, true);
        strike(&mut ui, held, vec![key_event(held, pressed, pressed)]);
        assert_eq!(says(&ui, KEYPAD_NOTE), shown, "{pressed:?}");
    }
}
