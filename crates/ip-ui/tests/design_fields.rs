//! The panels of sensors, clocks, calendars and tables, and what every item has.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Modifiers;
use ip_model::{DisplayItem, SensorItem};

fn opened(dir: &TempDir, item: DisplayItem) -> Ui {
    let name = name_of(&item);
    let mut ui = design(dir, vec![item]);
    click_row(&mut ui, &name, Modifiers::NONE);
    ui
}

fn sensor_item() -> DisplayItem {
    let mut item = SensorItem::default();
    item.base.name = "temp".into();
    item.style.font = "Arial".into();
    item.binding.sensor_name = "CPU Package".into();
    DisplayItem::Sensor(item)
}

fn sensor(ui: &Ui) -> SensorItem {
    let DisplayItem::Sensor(item) = first_item(ui) else {
        panic!("not a sensor");
    };
    item
}

#[test]
fn every_switch_of_a_sensor_changes_its_property() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, sensor_item());
    assert!(says(&ui, "CPU Package"));
    assert!(shows(&ui, "HWiNFO Sensor"), "where it comes from");
    for label in [
        "Absolute",
        "Show Name",
        "Show Unit",
        "Thousands Separator",
        "Auto-scale value and unit",
        "Separate unit from value with a space",
        "Divide",
        "Override Precision",
        "Override Unit",
    ] {
        click(&mut ui, label);
    }
    let item = sensor(&ui);
    assert!(!item.absolute_addition && item.show_name && !item.show_unit);
    assert!(item.show_thousands_separator && item.auto_scale);
    assert!(item.separate_unit_with_space && item.division_toggle);
    assert!(item.override_precision && item.override_unit);
}

#[test]
fn every_value_of_a_sensor_keeps_to_its_limits() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, sensor_item());
    click(&mut ui, "Override Precision");
    click(&mut ui, "Override Unit");
    choose(&mut ui, "Reading", "MAX");
    write_number(&mut ui, "Multiplier (toggle for divisor)", "0,5");
    write_number(&mut ui, "Modifier", "-32000");
    write_number(&mut ui, "Precision", "7");
    write(&mut ui, "Unit", "rpm");
    write_number(&mut ui, "≥ Threshold #1", "60,5");
    write_number(&mut ui, "≥ Threshold #2", "-3");
    write(&mut ui, "Threshold #1 Color", "#112233");
    write(&mut ui, "Threshold #2 Color", "#445566");
    let item = sensor(&ui);
    assert_eq!(item.binding.value_type, ip_model::SensorValueType::Max);
    assert_eq!(item.multiplication_modifier, 1.0, "at least 1");
    assert_eq!(item.addition_modifier, -32000.0);
    assert_eq!((item.precision, item.unit.as_str()), (3, "rpm"));
    assert_eq!((item.threshold1, item.threshold2), (60.5, 0.0));
    assert_eq!(item.threshold1_color, "#FF112233");
    assert_eq!(item.threshold2_color, "#FF445566");
}

fn format_of(ui: &Ui) -> String {
    match first_item(ui) {
        DisplayItem::Clock(item) => item.format,
        DisplayItem::Calendar(item) => item.format,
        _ => panic!("no date"),
    }
}

#[test]
fn a_clock_takes_templates_parts_and_shows_a_preview() {
    let dir = TempDir::new();
    let mut ui = design(&dir, Vec::new());
    click(&mut ui, "+ Clock");
    assert!(shows(&ui, "03:45:30 PM"), "preview of the default format");
    choose(&mut ui, "Quick Templates", "Time 24-hour (15:45)");
    assert!(shows(&ui, "15:45"));
    click(&mut ui, "ss");
    assert_eq!(format_of(&ui), "HH:mmss");
    // The texts of the previews are those of `tools/oracle/ui-design`.
    assert!(shows(&ui, "15:4530"));
    write(&mut ui, "Custom Format", "%");
    assert!(shows(&ui, "Invalid format"));
}

#[test]
fn a_calendar_offers_the_parts_of_a_date() {
    let dir = TempDir::new();
    let mut ui = design(&dir, Vec::new());
    click(&mut ui, "+ Calendar");
    assert!(shows(&ui, "25/12/2024") && shows(&ui, "yyyy"));
    assert!(!shows(&ui, "tt"));
    choose(&mut ui, "Quick Templates", "ISO Date (2024-12-25)");
    assert!(shows(&ui, "2024-12-25"));
}

#[test]
fn a_table_has_its_header_rows_and_format() {
    let dir = TempDir::new();
    let mut item = ip_model::TableSensorItem::default();
    item.base.name = "table".into();
    item.sensor_name = "Processes".into();
    item.sensor_type = ip_model::SensorType::Plugin;
    let mut ui = opened(&dir, DisplayItem::TableSensor(item));
    click(&mut ui, "Show headers");
    write_number(&mut ui, "Max Rows", "4");
    assert!(shows(&ui, "Plugin Sensor"));
    assert!(
        says(&ui, "[Column Number]:[Pixel Width]"),
        "the format is told"
    );
    write(&mut ui, "Table Format (Press tab to apply)", "0:20|1:5");
    let DisplayItem::TableSensor(item) = first_item(&ui) else {
        panic!("not a table");
    };
    assert!(!item.show_header);
    assert_eq!((item.max_rows, item.table_format.as_str()), (4, "0:20|1:5"));
}

#[test]
fn the_arrows_of_the_panel_move_every_selected_item() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0), text_at("b", 50, 50)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    click_row(&mut ui, "b", Modifiers::COMMAND);
    click(&mut ui, "Move Right");
    click(&mut ui, "5 px");
    click(&mut ui, "Move Down");
    write_number(&mut ui, "Position X", "7,9");
    let items = session(&ui).items();
    let at = |i: usize| items[i].base().map(|b| (b.x, b.y)).unwrap();
    // The boxes change the first only, and truncate.
    assert_eq!((at(0), at(1)), ((7, 10), (55, 60)));
    click(&mut ui, "Close Properties");
    assert!(selected(&ui).is_empty());
}

/// Values outside the limits of the panel, or finer than it shows, are not touched by
/// showing them: a file may hold them.
#[test]
fn showing_a_sensor_does_not_change_its_values() {
    let dir = TempDir::new();
    let DisplayItem::Sensor(mut item) = sensor_item() else {
        panic!("not a sensor");
    };
    item.multiplication_modifier = 0.000_123_456_789;
    item.addition_modifier = 1.234_567_890_123;
    item.threshold1 = -7.000_000_01;
    item.precision = 9;
    item.binding.hw_info_remote_index = 2;
    let ui = opened(&dir, DisplayItem::Sensor(item.clone()));
    assert!(shows(&ui, "HWiNFO Remote Sensor 2"));
    let shown = sensor(&ui);
    assert_eq!(shown.multiplication_modifier, item.multiplication_modifier);
    assert_eq!(shown.addition_modifier, item.addition_modifier);
    assert_eq!((shown.threshold1, shown.precision), (item.threshold1, 9));
    assert!(shows(&ui, "Save"), "nothing to save");
}
