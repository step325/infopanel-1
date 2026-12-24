//! The numeric field: what is typed waits until the field is left, and a click into it
//! and out of it changes nothing, however many decimals its value holds.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::Queryable;
use ip_model::{DisplayItem, SensorItem};

fn sensor(ui: &Ui) -> SensorItem {
    let DisplayItem::Sensor(item) = first_item(ui) else {
        panic!("not a sensor");
    };
    item
}

#[test]
fn entering_a_number_does_not_round_it() {
    let dir = TempDir::new();
    let mut item = SensorItem::default();
    item.base.name = "temp".into();
    item.style.font = "Arial".into();
    item.multiplication_modifier = 1.048_576;
    item.addition_modifier = 0.125;
    item.threshold1 = 1.234_56;
    item.threshold2 = 0.000_000_1;
    let mut ui = design(&dir, vec![DisplayItem::Sensor(item.clone())]);
    click_row(&mut ui, "temp", Modifiers::NONE);
    for field in [
        "Multiplier (toggle for divisor)",
        "Modifier",
        "≥ Threshold #1",
        "≥ Threshold #2",
    ] {
        enter_and_leave(&mut ui, field);
    }
    // Left by a click too.
    let field = "Multiplier (toggle for divisor)";
    ui.get_by_label(field).click();
    ui.run();
    click_row(&mut ui, "temp", Modifiers::NONE);
    let shown = sensor(&ui);
    assert_eq!(shown.multiplication_modifier, item.multiplication_modifier);
    assert_eq!(shown.addition_modifier, item.addition_modifier);
    assert_eq!(shown.threshold1, item.threshold1);
    assert_eq!(shown.threshold2, item.threshold2);
    assert!(shows(&ui, "Save"), "nothing to save");
}

fn profile_open(dir: &TempDir) -> Ui {
    detail(state(dir, &["One"]), Fake::default())
}

#[test]
fn a_number_being_typed_is_not_applied_digit_by_digit() {
    let dir = TempDir::new();
    let mut ui = profile_open(&dir);
    let before = first(&ui).width;
    type_number(&mut ui, "Width", "1");
    for digit in ["9", "2", "0"] {
        assert_eq!(first(&ui).width, before);
        ui.event(Event::Text(digit.to_owned()));
        ui.run();
    }
    assert_eq!(first(&ui).width, before);
    assert!(told(&ui).is_empty());
    ui.key_press(Key::Enter);
    ui.run();
    assert_eq!(first(&ui).width, 1920);
}

#[test]
fn a_typed_number_is_applied_by_a_click_elsewhere() {
    let dir = TempDir::new();
    let mut ui = profile_open(&dir);
    type_number(&mut ui, "Width", "321");
    click(&mut ui, "Topmost");
    assert_eq!(first(&ui).width, 321);
}

/// Press and release in the same frame, on a button that takes the field away.
fn click_in_one_frame(ui: &mut Ui, label: &str) {
    let pos = ui.get_all_by_label(label).next().unwrap().rect().center();
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let events = [Event::PointerMoved(pos), button(true), button(false)];
    ui.input_mut().events.extend(events);
    ui.run();
}

#[test]
fn a_typed_number_survives_a_one_frame_click_that_removes_its_field() {
    for leave in ["Close Panel", "Home", "New Profile"] {
        let dir = TempDir::new();
        let mut ui = profile_open(&dir);
        type_number(&mut ui, "Width", "777");
        click_in_one_frame(&mut ui, leave);
        assert_eq!(first(&ui).width, 777, "{leave}");
    }
}

#[test]
fn escape_and_a_text_that_is_no_number_leave_the_value() {
    let dir = TempDir::new();
    let mut ui = profile_open(&dir);
    let before = first(&ui).width;
    type_number(&mut ui, "Width", "321");
    ui.key_press(Key::Escape);
    ui.run();
    click(&mut ui, "Topmost");
    assert_eq!(first(&ui).width, before);
    write_number(&mut ui, "Width", "wide");
    assert_eq!(first(&ui).width, before);
    let value = before.to_string();
    let shown = ui.query_all_by_value(&value).count();
    assert!(shown > 0, "the field shows the value again");
}

#[test]
fn a_typed_number_is_applied_when_the_program_closes() {
    let dir = TempDir::new();
    let mut ui = profile_open(&dir);
    type_number(&mut ui, "Width", "321");
    eframe::App::on_exit(ui.state_mut(), None);
    assert_eq!(first(&ui).width, 321);
}
