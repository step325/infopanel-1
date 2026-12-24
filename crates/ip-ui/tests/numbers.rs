//! A click into a number and out of it changes nothing, however many decimals it holds.
//! Nearest: `showing_a_sensor_does_not_change_its_values`, which never enters a field.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Modifiers;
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
    item.threshold1 = 0.125;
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
