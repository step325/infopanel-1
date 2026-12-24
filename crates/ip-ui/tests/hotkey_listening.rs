//! When a box listens: how it is entered and what it says to the program. Nearest:
//! `tab_enters_the_box_and_goes_on_past_it` (`hotkey_system.rs`), which enters with Tab
//! alone; that file is at the limit of lines.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::sync::atomic::Ordering;

use common::*;
use eframe::egui::{Key, Modifiers, ViewportId, accesskit::Role};
use egui_kittest::kittest::{NodeT, Queryable};

const WAITING: &str = "Press a key combo...";
const UP: u8 = 0x26;

fn in_the_box(ui: &Ui) -> bool {
    let found = ui.get_by_role_and_label(Role::TextInput, "Hotkey");
    found.accesskit_node().is_focused()
}

fn listening(ui: &Ui) -> bool {
    let flag = ui.state().state().hotkey_listening();
    flag.load(Ordering::SeqCst)
}

fn press(ui: &mut Ui, key: Key) {
    ui.key_press(key);
    ui.run();
}

/// `egui` gives the focus of an arrow at the end of a frame.
#[test]
fn the_arrow_that_enters_the_box_is_not_captured() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    ui.key_press_modifiers(ctrl_alt(), Key::K);
    ui.run();
    press(&mut ui, Key::Tab);
    assert!(!in_the_box(&ui));
    tell(&mut ui, pressed(UP, Modifiers::NONE));
    press(&mut ui, Key::ArrowUp);
    assert!(in_the_box(&ui));
    assert_eq!(captured(&ui, "Hotkey"), WAITING);
}

#[test]
fn the_program_is_told_only_while_a_box_listens() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    assert!(!listening(&ui));
    focus(&mut ui, "Hotkey");
    assert!(listening(&ui));
    press(&mut ui, Key::Tab);
    assert!(!listening(&ui), "left with Tab");
    focus(&mut ui, "Hotkey");
    click(&mut ui, "Add");
    assert!(!listening(&ui), "left with a click");
    focus(&mut ui, "Hotkey");
    ui.state_mut().state_mut().go_to(ip_ui::Page::Home);
    ui.run();
    assert!(!listening(&ui), "the page is gone");
}

/// Alt+F4 and the like: the program keeps the message, `egui` sees nothing.
#[test]
fn a_press_the_program_alone_tells_is_captured() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    let alt = Modifiers::ALT;
    tell(&mut ui, pressed(0x73, alt));
    ui.step();
    ui.run();
    assert_eq!(captured(&ui, "Hotkey"), "Alt+F4");
    assert!(listening(&ui));
}

/// Minimized, or hidden in the notification area, `eframe` draws nothing: only `logic`
/// runs, and no box listens.
#[test]
fn a_window_minimized_or_hidden_listens_to_nothing() {
    for tray in [false, true] {
        let dir = TempDir::new();
        let mut ui = hotkeys_page(&dir);
        let state = ui.state_mut().state_mut();
        state.tray_available = tray;
        state.settings.ui.minimize_to_tray = tray;
        focus(&mut ui, "Hotkey");
        minimized(&mut ui, true);
        if tray {
            // Hidden, the system no longer says it is minimized.
            minimized(&mut ui, false);
        }
        assert!(listening(&ui), "drawn by the harness");
        let ctx = ui.ctx.clone();
        ui.state_mut().logic(&ctx);
        assert!(!listening(&ui), "tray: {tray}");
    }
}

fn minimized(ui: &mut Ui, is: bool) {
    let root = ui.input_mut().viewports.entry(ViewportId::ROOT);
    root.or_default().minimized = Some(is);
    ui.step();
}
