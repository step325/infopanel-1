//! The sizes of a profile are taken when their box is left, as a `NumberBox` of
//! `ProfilesPage.xaml` without `UpdateSourceTrigger` (deduced, not observed). Nearest:
//! `the_window_of_a_profile_switched_off_is_not_changed` and the others of
//! profile_placement.rs, which write a whole number in one event.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use ip_ui::Change;

fn opened(dir: &TempDir) -> Ui {
    detail(state(dir, &["One"]), Fake::default())
}

/// Clicks into a numeric field, takes all of it and types one key at a time, staying.
fn typing(ui: &mut Ui, label: &str, text: &str) {
    ui.get_by_role_and_label(Role::SpinButton, label).click();
    ui.run();
    ui.key_press_modifiers(Modifiers::COMMAND, Key::A);
    ui.run();
    for digit in text.chars() {
        ui.event(Event::Text(digit.to_string()));
        ui.run();
    }
}

fn press(ui: &mut Ui, key: Key) {
    ui.key_press(key);
    ui.run();
}

fn profile_changes(ui: &Ui) -> usize {
    let changes = told(ui).iter();
    changes
        .filter(|change| matches!(change, Change::Profile(_)))
        .count()
}

#[test]
fn a_size_typed_a_digit_at_a_time_is_taken_when_the_box_is_left() {
    let dir = TempDir::new();
    let mut ui = opened(&dir);
    let before = first(&ui).width;
    typing(&mut ui, "Width", "1920");
    assert_eq!((first(&ui).width, profile_changes(&ui)), (before, 0));
    press(&mut ui, Key::Tab);
    assert_eq!((first(&ui).width, profile_changes(&ui)), (1920, 1));
    typing(&mut ui, "Height", "481");
    press(&mut ui, Key::Enter);
    assert_eq!((first(&ui).height, profile_changes(&ui)), (481, 2));
}

/// As the setters of `Models/Profile.cs`: zero is not taken and the size stays.
#[test]
fn a_size_wiped_and_left_at_zero_stays_as_it_was() {
    let dir = TempDir::new();
    let mut ui = opened(&dir);
    let before = first(&ui).width;
    ui.get_by_role_and_label(Role::SpinButton, "Width").click();
    ui.run();
    press(&mut ui, Key::End);
    // Past the digits 3, 0 and 0, one at a time.
    for _ in 0..4 {
        press(&mut ui, Key::Backspace);
        assert_eq!(first(&ui).width, before);
    }
    ui.event(Event::Text("0".to_owned()));
    ui.run();
    press(&mut ui, Key::Tab);
    assert_eq!((first(&ui).width, profile_changes(&ui)), (before, 0));
}

#[test]
fn a_size_stays_when_the_box_is_left_by_any_click() {
    type Leave = fn(&mut Ui);
    let ways: [(&str, Leave); 4] = [
        ("menu", |ui| menu(ui, "Home")),
        ("close", |ui| click(ui, "Close Panel")),
        ("new profile", |ui| click(ui, "New Profile")),
        ("save", |ui| click(ui, "Save")),
    ];
    for (way, leave) in ways {
        let dir = TempDir::new();
        let mut ui = opened(&dir);
        typing(&mut ui, "Width", "321");
        leave(&mut ui);
        assert_eq!(first(&ui).width, 321, "{way}");
    }
}

#[test]
fn the_save_button_writes_the_size_still_being_typed() {
    let dir = TempDir::new();
    let mut ui = opened(&dir);
    typing(&mut ui, "Default Font Size", "33");
    click(&mut ui, "Save");
    let store = &ui.state().state().store;
    let list = store.load_profiles().unwrap().value().unwrap();
    let saved = list.profiles[0].known().unwrap();
    assert_eq!(saved.font_size, 33);
}
