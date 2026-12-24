//! The fields that reach the model while they are typed in, as the `TextChanged` handlers
//! of the original (`CommonProperties.xaml.cs:107-129`, `TextProperties.xaml.cs:227`,
//! `SensorProperties.xaml.cs:33-90`). Nearest:
//! `what_a_field_holds_is_applied_when_it_is_left` (`numbers.rs`), about the others.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Modifiers, accesskit::Role};
use egui_kittest::kittest::Queryable;
use ip_model::{DisplayItem, SensorItem};

fn shown(ui: &Ui, label: &str) -> String {
    let field = ui.get_by_role_and_label(Role::SpinButton, label);
    field.value().unwrap_or_default()
}

#[test]
fn the_position_and_the_size_of_a_text_follow_what_is_typed() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 1, 2)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    type_number(&mut ui, "Position X", "7,9");
    type_number(&mut ui, "Position Y", "-4");
    type_number(&mut ui, "Font Size", "33");
    let mut item = first_item(&ui);
    let at = item.base().map(|base| (base.x, base.y)).unwrap();
    assert_eq!(at, (7, -4), "truncated, as `(int)` does");
    assert_eq!(item.style_mut().unwrap().font_size, 33);
    type_number(&mut ui, "Position X", "7,9");
    assert_eq!(shown(&ui, "Position X"), "7,9", "the text stays the user's");
}

#[test]
fn a_text_that_is_no_number_or_refused_is_not_written() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 1, 2)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    for (label, typed) in [("Position X", "-"), ("Position Y", ""), ("Font Size", "0")] {
        type_number(&mut ui, label, typed);
    }
    let mut item = first_item(&ui);
    assert_eq!(item.base().map(|base| (base.x, base.y)), Some((1, 2)));
    assert_eq!(item.style_mut().unwrap().font_size, 20);
}

fn sensor(ui: &Ui) -> SensorItem {
    match first_item(ui) {
        DisplayItem::Sensor(item) => item,
        _ => panic!("not a sensor"),
    }
}

#[test]
fn the_numbers_of_a_sensor_follow_but_not_the_multiplier() {
    let dir = TempDir::new();
    let mut item = SensorItem::default();
    item.base.name = "temp".into();
    item.style.font = "Arial".into();
    item.override_precision = true;
    let mut ui = design(&dir, vec![DisplayItem::Sensor(item)]);
    click_row(&mut ui, "temp", Modifiers::NONE);
    type_number(&mut ui, "Precision", "7");
    assert_eq!(sensor(&ui).precision, 3);
    type_number(&mut ui, "≥ Threshold #1", "40");
    assert_eq!(sensor(&ui).threshold1, 40.0);
    type_number(&mut ui, "≥ Threshold #2", "80");
    assert_eq!(sensor(&ui).threshold2, 80.0);
    type_number(&mut ui, "Modifier", "-32000");
    assert_eq!(sensor(&ui).addition_modifier, -32000.0);
    type_number(&mut ui, "Multiplier (toggle for divisor)", "8");
    assert_eq!(sensor(&ui).multiplication_modifier, 1.0);
}

/// A field without a handler waits until it is left.
#[test]
fn the_fixed_width_waits() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    type_number(&mut ui, "Fixed Width", "90");
    assert_eq!(first_item(&ui).style_mut().unwrap().width, 0);
}
