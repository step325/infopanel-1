//! A combination as the system tells it, and the box used from the keyboard. Nearest:
//! `the_code_the_program_tells_wins_over_what_egui_says` (`hotkey_names.rs`), which gives
//! the same modifiers to both and every event in a frame of its own, past the hook that
//! splits them; that file is at the limit of lines.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Event, Key, Modifiers, accesskit::Role, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use ip_model::Shortcut;

const WAITING: &str = "Press a key combo...";
const TAB: u8 = 0x09;

fn focused(ui: &Ui, role: Role, label: &str) -> bool {
    let mut found = ui.query_all_by_role_and_label(role, label);
    found.any(|node| node.accesskit_node().is_focused())
}

fn in_the_box(ui: &Ui) -> bool {
    focused(ui, Role::TextInput, "Hotkey")
}

/// Whether the focus is on the list after the box.
fn on_the_next(ui: &Ui) -> bool {
    let lists = ui.query_all_by_role_and_label(Role::ComboBox, "Panel");
    let last = lists.last().unwrap();
    last.accesskit_node().is_focused()
}

/// What `egui` says of a press with `held`, after the mouse moved: the hook of the
/// window puts them in two frames.
fn after_a_move(held: Modifiers, key: Key) -> Vec<Event> {
    vec![
        Event::PointerMoved(pos2(5.0, 5.0)),
        Event::ModifiersChanged(held),
        key_event(held, key, key),
    ]
}

/// While AltGr is held `egui-winit` says neither Ctrl nor Alt.
#[test]
fn the_modifiers_are_those_of_the_system() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    tell(&mut ui, pressed(0x51, ctrl_alt()));
    let none = Modifiers::NONE;
    strike(&mut ui, none, vec![key_event(none, Key::Q, Key::Q)]);
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+Q");
}

#[test]
fn an_event_of_egui_in_a_later_frame_changes_nothing() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    tell(&mut ui, pressed(0x6D, ctrl_alt()));
    same_frame(&mut ui, after_a_move(ctrl_alt(), Key::Minus));
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+Subtract");
}

/// The multiply key of the keypad: `egui` has no event for it.
#[test]
fn a_press_egui_does_not_tell_keeps_modifiers_released_since() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    tell(&mut ui, pressed(0x6A, ctrl_alt()));
    let held = Event::ModifiersChanged(ctrl_alt());
    same_frame(
        &mut ui,
        vec![held, Event::ModifiersChanged(Modifiers::NONE)],
    );
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+Multiply");
}

#[test]
fn two_presses_between_two_frames_are_both_heard() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    tell(&mut ui, pressed(0x4B, ctrl_alt()));
    tell(&mut ui, pressed(TAB, Modifiers::NONE));
    // Typing ends a frame before Tab: the focus must still move once.
    let none = Modifiers::NONE;
    let typed = vec![key_event(none, Key::K, Key::K), key_pressed(Key::Tab)];
    same_frame(&mut ui, typed);
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+K");
    assert!(on_the_next(&ui), "the list after the box has the focus");
}

#[test]
fn tab_with_what_altgr_holds_is_a_combination() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    tell(&mut ui, pressed(TAB, ctrl_alt()));
    same_frame(&mut ui, vec![key_pressed(Key::Tab)]);
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+Tab");
    assert!(in_the_box(&ui));
}

/// The names observed by `tools/oracle/virtual-codes` (`Key.ToString()`) against those
/// `XmlSerializer` writes.
#[test]
fn the_name_shown_is_that_of_to_string_the_name_saved_that_of_xml() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    let cases = [
        (0x21, "PageUp"),
        (0xDB, "OemOpenBrackets"),
        (0xDE, "OemQuotes"),
        (0xE2, "OemBackslash"),
        (0xF3, "DbeSbcsChar"),
        (0xBF, "OemQuestion"),
    ];
    for (code, shown) in cases {
        tell(&mut ui, pressed(code, ctrl_alt()));
        ui.run();
        assert_eq!(captured(&ui, "Hotkey"), format!("Ctrl+Alt+{shown}"));
    }
    pick_in_form(&mut ui, "Panel", "Model Unknown");
    pick_in_form(&mut ui, "Profile", "One");
    click(&mut ui, "Add");
    assert_eq!(bindings(&ui), ["Alt Control|Oem2|Thermalright|R1|p2"]);
    assert!(shows(&ui, "Ctrl+Alt+OemQuestion"));
    let refused = [Shortcut {
        modifiers: "Alt Control".to_owned(),
        key: "Oem2".to_owned(),
    }];
    let state = ui.state_mut().state_mut();
    state.hotkeys_registered(&refused);
    let message = &state.pending_notices()[0].message;
    assert!(message.contains("Hotkey Ctrl+Alt+OemQuestion was saved"));
}

fn tab(ui: &mut Ui) {
    ui.key_press(Key::Tab);
    ui.run();
}

/// From the top of the page, with Tab alone.
fn tab_into_the_box(ui: &mut Ui) {
    for _ in 0..200 {
        tab(ui);
        if in_the_box(ui) {
            return;
        }
    }
    panic!("Tab never stops in the box");
}

#[test]
fn tab_enters_the_box_and_goes_on_past_it() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    tab_into_the_box(&mut ui);
    assert_eq!(captured(&ui, "Hotkey"), WAITING);
    ui.key_press_modifiers(ctrl_alt(), Key::F1);
    ui.run();
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+F1");
    tab(&mut ui);
    assert!(on_the_next(&ui), "Tab goes to the list after the box");
    tab(&mut ui);
    tab(&mut ui);
    assert!(focused(&ui, Role::Button, "Add"));
}

/// `HotkeyCapture_PreviewKeyDown` takes them as any other.
#[test]
fn escape_enter_and_backspace_are_captured_as_the_original_does() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    tab_into_the_box(&mut ui);
    let cases = [
        (Key::Escape, "Escape"),
        (Key::Enter, "Return"),
        (Key::Backspace, "Back"),
    ];
    for (key, name) in cases {
        ui.key_press(key);
        ui.run();
        assert_eq!(captured(&ui, "Hotkey"), name);
        assert!(in_the_box(&ui), "{name}");
    }
}
