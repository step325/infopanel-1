//! A click and a press that arrive between two frames: the hook of the window gives them
//! to several rounds, the queue of the system is full from the first. Nearest:
//! `two_presses_between_two_frames_are_both_heard` (`hotkey_system.rs`), with no click and
//! a box that has the focus already; that file is at the limit of lines.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Event, Key, Modifiers, PointerButton, accesskit::Role};
use egui_kittest::kittest::{NodeT, Queryable};
use ip_model::Shortcut;
use ip_plugins::{ConfigType, Origin};
use serde_json::json;

const TAB: u8 = 0x09;

/// The stopwatch, whose card also has a text box.
fn stopwatch(dir: &TempDir) -> Ui {
    let mut module = module("watch");
    module.config_properties = vec![property("City", ConfigType::String, json!("Roma"))];
    let watch = card("InfoPanel.StopWatch", Origin::Bundled, module);
    plugins_page(dir, vec![watch], |_| {})
}

/// The events of a click on the middle of a box.
fn click_on(ui: &Ui, role: Role, label: &str) -> Vec<Event> {
    let pos = ui.get_by_role_and_label(role, label).rect().center();
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    vec![Event::PointerMoved(pos), button(true), button(false)]
}

/// The press of a chord as `egui` says it, with the change of the modifiers around it.
fn chord(held: Modifiers, key: Key) -> [Event; 3] {
    [
        Event::ModifiersChanged(held),
        key_event(held, key, key),
        Event::ModifiersChanged(Modifiers::NONE),
    ]
}

fn saved(ui: &Ui) -> [Shortcut; 2] {
    let all = &ui.state().state().settings.stopwatch;
    [all.start.clone(), all.stop.clone()]
}

fn ctrl_alt_k() -> Shortcut {
    Shortcut {
        modifiers: "Alt Control".to_owned(),
        key: "K".to_owned(),
    }
}

#[test]
fn a_press_after_a_click_belongs_to_the_box_clicked() {
    let dir = TempDir::new();
    let mut ui = stopwatch(&dir);
    focus(&mut ui, "Start");
    let mut events = click_on(&ui, Role::TextInput, "Stop");
    events.extend(chord(ctrl_alt(), Key::K));
    tell(&mut ui, pressed(0x4B, ctrl_alt()));
    same_frame(&mut ui, events);
    assert_eq!(saved(&ui), [Shortcut::default(), ctrl_alt_k()]);
}

#[test]
fn a_click_and_a_press_together_are_taken_by_a_box_without_the_focus() {
    let dir = TempDir::new();
    // With and without a change of the modifiers between the two.
    for with_change in [true, false] {
        let mut ui = hotkeys_page(&dir);
        let mut events = click_on(&ui, Role::TextInput, "Hotkey");
        if with_change {
            events.extend(chord(ctrl_alt(), Key::K));
        } else {
            events.push(key_event(ctrl_alt(), Key::K, Key::K));
        }
        tell(&mut ui, pressed(0x4B, ctrl_alt()));
        same_frame(&mut ui, events);
        assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+K", "{with_change}");
    }
}

#[test]
fn the_box_that_is_losing_the_focus_takes_nothing() {
    let dir = TempDir::new();
    let mut ui = stopwatch(&dir);
    focus(&mut ui, "Start");
    let mut events = click_on(&ui, Role::TextInput, "City");
    events.extend(chord(Modifiers::SHIFT, Key::A));
    events.insert(events.len() - 1, Event::Text("A".to_owned()));
    tell(&mut ui, pressed(0x41, Modifiers::SHIFT));
    same_frame(&mut ui, events);
    assert_eq!(saved(&ui), [Shortcut::default(), Shortcut::default()]);
}

/// A Tab pressed while no box listened must not be heard by the next one.
#[test]
fn what_was_pressed_with_no_box_listening_is_forgotten() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    tell(&mut ui, pressed(TAB, Modifiers::NONE));
    ui.run();
    let events = click_on(&ui, Role::TextInput, "Hotkey");
    tell(&mut ui, pressed(0x4B, ctrl_alt()));
    let mut events = events;
    events.extend(chord(ctrl_alt(), Key::K));
    same_frame(&mut ui, events);
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+K");
}

/// The release of Tab is in a round after its press.
#[test]
fn a_tab_pressed_and_released_together_still_moves_the_focus() {
    let dir = TempDir::new();
    let mut ui = hotkeys_page(&dir);
    focus(&mut ui, "Hotkey");
    tell(&mut ui, pressed(0x4B, ctrl_alt()));
    ui.run();
    tell(&mut ui, pressed(TAB, Modifiers::NONE));
    let mut release = key_pressed(Key::Tab);
    if let Event::Key { pressed, .. } = &mut release {
        *pressed = false;
    }
    same_frame(&mut ui, vec![key_pressed(Key::Tab), release]);
    assert_eq!(captured(&ui, "Hotkey"), "Ctrl+Alt+K");
    let lists = ui.query_all_by_role_and_label(Role::ComboBox, "Panel");
    assert!(lists.last().unwrap().accesskit_node().is_focused());
}
