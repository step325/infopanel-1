//! Undo of a number still being typed, and the text of a field that belongs to another
//! profile. Nearest: `a_box_shown_again_holds_the_value` (`leaving_a_box.rs`), which
//! leaves the box before Undo.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Key, Modifiers};

fn position(ui: &Ui) -> i32 {
    first_item(ui).base().unwrap().x
}

#[test]
fn undo_takes_back_a_number_still_being_typed() {
    for (label, before) in [("Position X", 1), ("Fixed Width", 0)] {
        let dir = TempDir::new();
        let mut ui = design(&dir, vec![text_at("a", 1, 0)]);
        click_row(&mut ui, "a", Modifiers::NONE);
        type_number(&mut ui, label, "55");
        click(&mut ui, "Undo");
        let mut item = first_item(&ui);
        let now = match label {
            "Position X" => position(&ui),
            _ => item.style_mut().unwrap().width,
        };
        assert_eq!(now, before, "{label}");
    }
}

#[test]
fn ctrl_z_never_brings_the_text_of_another_profile() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One", "Two"]);
    let list = ip_model::DisplayItems {
        items: vec![text_at("One", 77, 0)],
        ..Default::default()
    };
    state.store.save_items(&guid(1), &list).unwrap();
    state.go_to(ip_ui::Page::Design);
    let mut ui = harness(state, Fake::default());
    ui.set_size(eframe::egui::vec2(1800.0, 2000.0));
    ui.run();
    click_row(&mut ui, "One", Modifiers::NONE);
    enter_and_leave(&mut ui, "Position X");
    ui.state_mut().state_mut().select(guid(2));
    ui.run();
    click_row(&mut ui, "Two", Modifiers::NONE);
    let x = |ui: &Ui| {
        let session = &ui.state().state().sessions[&guid(2)];
        session.items()[0].base().unwrap().x
    };
    let before = x(&ui);
    enter(&mut ui, "Position X");
    ui.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    ui.run();
    ui.key_press(Key::Tab);
    ui.run();
    assert_eq!(x(&ui), before);
}
