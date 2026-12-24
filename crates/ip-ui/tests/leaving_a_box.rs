//! What was typed in a box stays when the box is left by a click, which may take the box
//! itself off the screen. Nearest: `a_table_has_its_header_rows_and_format` and
//! `the_text_is_the_name_and_colors_are_typed`, which leave with Tab.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Modifiers;
use egui_kittest::kittest::Queryable;
use ip_model::{DisplayItem, TableSensorItem};

const FORMAT: &str = "Table Format (Press tab to apply)";

fn table(dir: &TempDir) -> Ui {
    let mut table = TableSensorItem::default();
    table.base.name = "table".into();
    let items = vec![DisplayItem::TableSensor(table), text_at("a", 0, 0)];
    let mut ui = design(dir, items);
    click_row(&mut ui, "table", Modifiers::NONE);
    ui
}

fn format_of(item: &DisplayItem) -> String {
    match item {
        DisplayItem::TableSensor(item) => item.table_format.clone(),
        _ => panic!("not a table"),
    }
}

#[test]
fn a_table_format_stays_when_another_row_is_clicked() {
    let dir = TempDir::new();
    let mut ui = table(&dir);
    type_in(&mut ui, FORMAT, "0:20|1:5");
    click_row(&mut ui, "a", Modifiers::NONE);
    assert_eq!(format_of(&first_item(&ui)), "0:20|1:5");
}

#[test]
fn a_table_format_is_saved_by_a_click_on_save() {
    let dir = TempDir::new();
    let mut ui = table(&dir);
    click(&mut ui, "Show headers");
    type_in(&mut ui, FORMAT, "0:20|1:5");
    click(&mut ui, "Save*");
    let store = &ui.state().state().store;
    let saved = store.load_items(&guid(1)).unwrap().value().unwrap();
    assert_eq!(format_of(&saved.items[0]), "0:20|1:5");
    assert!(shows(&ui, "Save"), "nothing left to save");
}

#[test]
fn a_color_stays_when_the_box_is_left_by_any_click() {
    type Leave = fn(&mut Ui);
    let ways: [(&str, Leave); 3] = [
        ("canvas", |ui| {
            let empty = on_canvas(ui, 400.0, 300.0);
            drag(ui, empty, empty);
        }),
        ("row", |ui| click_row(ui, "b", Modifiers::NONE)),
        ("menu", |ui| menu(ui, "Home")),
    ];
    for (way, leave) in ways {
        let dir = TempDir::new();
        let mut ui = design(&dir, vec![text_at("a", 0, 0), text_at("b", 0, 50)]);
        click(&mut ui, "100%");
        click_row(&mut ui, "a", Modifiers::NONE);
        type_in(&mut ui, "Font Color", "#112233");
        leave(&mut ui);
        let color = first_item(&ui).style_mut().map(|s| s.color.clone());
        assert_eq!(color.as_deref(), Some("#FF112233"), "{way}");
    }
}

#[test]
fn a_color_of_the_settings_stays_when_the_page_is_left() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    type_in(&mut ui, "Selected item color", "#112233");
    menu(&mut ui, "Home");
    let color = &settings(&ui).editor.selected_item_color;
    assert_eq!(color, "#FF112233");
}

/// A box shown again holds the value of its item, not what was once typed in it.
#[test]
fn a_box_shown_again_holds_the_value() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0), text_at("b", 0, 50)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    type_in(&mut ui, "Font Color", "#112233");
    click_row(&mut ui, "b", Modifiers::NONE);
    click(&mut ui, "Undo");
    click_row(&mut ui, "a", Modifiers::NONE);
    assert!(ui.query_all_by_value("#112233").next().is_none());
}
