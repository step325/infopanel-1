//! "Global Hotkeys" of the USB panels page (`UsbPanelsPage.xaml.cs:291-495`). Nearest:
//! `a_panel_shows_name_place_size_and_state` (`panels.rs`), which prepares a saved panel
//! and no hotkey.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Event, Key, Modifiers, accesskit::Role};
use egui_kittest::kittest::Queryable;
use ip_model::Shortcut;
use ip_ui::Change;

const EMPTY: &str = "Click and press a key combo";

#[test]
fn a_hotkey_is_added_once_everything_is_said() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    assert!(says(&ui, "Global hotkeys are system-wide"));
    assert_eq!(captured(&ui, "Hotkey"), EMPTY);
    click(&mut ui, "Add");
    assert!(says(&ui, "Please capture a hotkey first."));
    capture(&mut ui, "Hotkey", Modifiers::NONE, Key::A);
    assert_eq!(captured(&ui, "Hotkey"), "A");
    click(&mut ui, "Add");
    assert!(says(&ui, "At least one modifier key"));
    capture(&mut ui, "Hotkey", ctrl_alt(), Key::Num1);
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+D1");
    click(&mut ui, "Add");
    assert!(says(&ui, "Please select a panel."));
    pick_in_form(&mut ui, "Panel", "Model Unknown");
    click(&mut ui, "Add");
    assert!(says(&ui, "Please select a profile."));
    assert!(bindings(&ui).is_empty());
    pick_in_form(&mut ui, "Profile", "Two");
    click(&mut ui, "Add");
    assert_eq!(bindings(&ui), ["Alt Control|D1|Thermalright|R1|p2"]);
    assert_eq!(told(&ui), [Change::Settings]);
    assert!(shows(&ui, "Ctrl+Alt+D1"));
    assert!(shows(&ui, "Switch Model Unknown to profile Two"));
    assert_eq!(captured(&ui, "Hotkey"), EMPTY);
    // A combination serves one hotkey only.
    capture(&mut ui, "Hotkey", ctrl_alt(), Key::Num1);
    pick_in_form(&mut ui, "Panel", "Model REV_88INCH_USB");
    pick_in_form(&mut ui, "Profile", "One");
    click(&mut ui, "Add");
    assert!(says(&ui, "already assigned"));
    assert_eq!(bindings(&ui).len(), 1);
    capture(&mut ui, "Hotkey", Modifiers::SHIFT, Key::F5);
    click(&mut ui, "Add");
    // As the original, a Turzx hotkey has no location.
    assert_eq!(bindings(&ui)[1], "Shift|F5|Turing|T1|");
}

#[test]
fn a_hotkey_is_edited_in_its_place_and_removed() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    let both = [
        (Key::F1, "Model REV_88INCH_USB"),
        (Key::F2, "Model Unknown"),
    ];
    for (pressed, panel) in both {
        capture(&mut ui, "Hotkey", ctrl_alt(), pressed);
        pick_in_form(&mut ui, "Panel", panel);
        pick_in_form(&mut ui, "Profile", "One");
        click(&mut ui, "Add");
    }
    assert!(!shows(&ui, "Cancel"));
    edit_first(&mut ui);
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+F1");
    click(&mut ui, "Cancel");
    assert_eq!(captured(&ui, "Hotkey"), EMPTY);
    // Saving it as it is asks for a registration again (`bindings[index] = binding`).
    edit_first(&mut ui);
    let before = told(&ui).len();
    click(&mut ui, "Save");
    assert_eq!(told(&ui)[before..], [Change::Settings]);
    edit_first(&mut ui);
    // Its own combination is not a duplicate; the rest of the form is as saved.
    pick_in_form(&mut ui, "Profile", "Two");
    click(&mut ui, "Save");
    let second = "Alt Control|F2|Thermalright|R1|p2";
    assert_eq!(bindings(&ui), ["Alt Control|F1|Turing|T1|", second]);
    assert!(shows(&ui, "Switch Model REV_88INCH_USB to profile Two"));
    ui.get_all_by_label("Remove Hotkey").next().unwrap().click();
    ui.run();
    assert_eq!(bindings(&ui), [second]);
}

fn edit_first(ui: &mut Ui) {
    ui.get_all_by_label("Edit Hotkey").next().unwrap().click();
    ui.run();
}

/// egui turns these chords into clipboard events, and never says the Windows key.
#[test]
fn the_clipboard_chords_and_the_windows_key_are_captured() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    ui.get_by_role_and_label(Role::TextInput, "Hotkey").click();
    ui.run();
    ui.event(Event::Copy);
    ui.run();
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+C");
    let mut win = pressed(0x21, Modifiers::NONE);
    win.modifiers.windows = true;
    tell(&mut ui, win);
    ui.run();
    // Shown as `Key.ToString()` says it (observed); the file writes `Prior`.
    assert_eq!(captured(&ui, "Hotkey"), "Win+PageUp");
}

#[test]
fn a_combination_the_system_refuses_is_told_once() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    capture(&mut ui, "Hotkey", ctrl_alt(), Key::F1);
    pick_in_form(&mut ui, "Panel", "Model REV_88INCH_USB");
    pick_in_form(&mut ui, "Profile", "One");
    click(&mut ui, "Add");
    let failed = [Shortcut {
        modifiers: "Alt Control".to_owned(),
        key: "F1".to_owned(),
    }];
    let state = ui.state_mut().state_mut();
    assert!(state.hotkey_awaiting_answer(), "just saved");
    state.hotkeys_registered(&failed);
    assert!(!state.hotkey_awaiting_answer());
    let warned = "Hotkey Ctrl+Alt+F1 was saved but could not be registered";
    assert!(state.pending_notices()[0].message.contains(warned));
    ui.run();
    assert!(shows(&ui, "(not registered)"));
    let state = ui.state_mut().state_mut();
    state.hotkeys_registered(&failed);
    assert!(state.pending_notices().is_empty(), "not at every change");
    state.hotkeys_registered(&[]);
    ui.run();
    assert!(!shows(&ui, "(not registered)"));
}
