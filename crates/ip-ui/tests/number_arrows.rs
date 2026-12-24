//! Up and Down in a numeric field: the step of the original, never out of the limits.
//! Nearest: the tests of the limits (`profile_detail.rs`, `design_properties.rs`,
//! `settings.rs`), which only type; `numbers.rs` has no room for three pages.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Key, Modifiers};

/// Presses a key `times` times in a field, then leaves it.
fn press(ui: &mut Ui, label: &str, key: Key, times: usize) {
    enter(ui, label);
    for _ in 0..times {
        ui.key_press(key);
        ui.run();
    }
    ui.key_press(Key::Tab);
    ui.run();
}

#[test]
fn the_arrows_step_the_size_and_the_scale_of_a_profile() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write_number(&mut ui, "Width", "100");
    press(&mut ui, "Width", Key::ArrowUp, 1);
    assert_eq!(first(&ui).width, 101);
    press(&mut ui, "Width", Key::ArrowDown, 2);
    assert_eq!(first(&ui).width, 99);
    write_number(&mut ui, "Global Font Scale", "0,11");
    press(&mut ui, "Global Font Scale", Key::ArrowDown, 3);
    assert_eq!(first(&ui).font_scale, 0.1);
    press(&mut ui, "Global Font Scale", Key::ArrowUp, 1);
    assert_eq!(first(&ui).font_scale, 0.11);
    write_number(&mut ui, "Global Font Scale", "10");
    press(&mut ui, "Global Font Scale", Key::ArrowUp, 1);
    assert_eq!(first(&ui).font_scale, 10.0);
    write_number(&mut ui, "Width", "1");
    press(&mut ui, "Width", Key::ArrowDown, 1);
    assert_eq!(first(&ui).width, 1, "a size stays above zero");
}

#[test]
fn an_arrow_applies_what_is_typed_first() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    type_number(&mut ui, "Width", "500");
    ui.key_press(Key::ArrowUp);
    ui.run();
    assert_eq!(first(&ui).width, 501);
}

#[test]
fn the_arrows_keep_the_limits_of_an_item() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    press(&mut ui, "Fixed Width", Key::ArrowDown, 1);
    press(&mut ui, "Rotation °", Key::ArrowUp, 2);
    let width = |ui: &Ui| first_item(ui).style_mut().unwrap().width;
    let rotation = |ui: &Ui| first_item(ui).base().unwrap().rotation;
    assert_eq!((width(&ui), rotation(&ui)), (0, 2));
    press(&mut ui, "Fixed Width", Key::ArrowUp, 1);
    write_number(&mut ui, "Rotation °", "-180");
    press(&mut ui, "Rotation °", Key::ArrowDown, 1);
    assert_eq!((width(&ui), rotation(&ui)), (1, -180));
}

#[test]
fn the_arrows_of_the_grid_step_by_five() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    let spacing = |ui: &Ui| settings(ui).editor.grid_lines_spacing;
    write_number(&mut ui, "Grid spacing in px", "5");
    press(&mut ui, "Grid spacing in px", Key::ArrowDown, 1);
    assert_eq!(spacing(&ui), 5.0);
    press(&mut ui, "Grid spacing in px", Key::ArrowUp, 2);
    assert_eq!(spacing(&ui), 15.0);
}

#[test]
fn the_arrows_keep_the_floor_of_the_multiplier_and_the_thresholds() {
    let dir = TempDir::new();
    let mut item = ip_model::SensorItem::default();
    item.base.name = "temp".into();
    item.style.font = "Arial".into();
    let mut ui = design(&dir, vec![ip_model::DisplayItem::Sensor(item)]);
    click_row(&mut ui, "temp", Modifiers::NONE);
    let values = |ui: &Ui| match first_item(ui) {
        ip_model::DisplayItem::Sensor(item) => (item.multiplication_modifier, item.threshold1),
        _ => (0.0, 0.0),
    };
    press(
        &mut ui,
        "Multiplier (toggle for divisor)",
        Key::ArrowDown,
        1,
    );
    press(&mut ui, "≥ Threshold #1", Key::ArrowDown, 1);
    assert_eq!(values(&ui), (1.0, 0.0));
    press(&mut ui, "Multiplier (toggle for divisor)", Key::ArrowUp, 1);
    press(&mut ui, "≥ Threshold #1", Key::ArrowUp, 2);
    assert_eq!(values(&ui), (2.0, 2.0));
}
