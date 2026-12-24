//! The buttons of a numeric field and PageUp/PageDown, as the `NumberBox` of the original
//! (WPF-UI 4.2.0: buttons inline, `LargeChange` 10 unless the `.xaml` says). Nearest:
//! `number_arrows.rs`, about Up and Down. A button held down repeats its step, as the
//! `RepeatButton` of the original.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;

fn page(ui: &mut Ui, label: &str, key: Key) {
    enter(ui, label);
    ui.key_press(key);
    ui.run();
    ui.key_press(Key::Tab);
    ui.run();
}

#[test]
fn a_number_changes_with_the_mouse_alone() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write_number(&mut ui, "Width", "100");
    click(&mut ui, "Increase Width");
    click(&mut ui, "Increase Width");
    click(&mut ui, "Decrease Width");
    assert_eq!(first(&ui).width, 101);
    type_number(&mut ui, "Width", "500");
    click(&mut ui, "Increase Width");
    assert_eq!(first(&ui).width, 501, "what is typed is applied first");
}

#[test]
fn page_up_and_down_take_the_large_step_of_each_field() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write_number(&mut ui, "Width", "100");
    page(&mut ui, "Width", Key::PageUp);
    assert_eq!(first(&ui).width, 110);
    write_number(&mut ui, "Global Font Scale", "1");
    page(&mut ui, "Global Font Scale", Key::PageDown);
    assert_eq!(first(&ui).font_scale, 0.9);
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    state.settings.ui.auto_start = true;
    let mut ui = on_page(state, ip_ui::Page::Settings, Fake::default());
    write_number(&mut ui, "Grid spacing in px", "20");
    page(&mut ui, "Grid spacing in px", Key::PageUp);
    assert_eq!(settings(&ui).editor.grid_lines_spacing, 30.0);
    let delay = settings(&ui).ui.auto_start_delay;
    page(&mut ui, "Startup delay (secs):", Key::PageUp);
    assert_eq!(settings(&ui).ui.auto_start_delay, delay + 5);
}

/// The step of the field itself, not one (`SettingsPage.xaml:587-594`).
#[test]
fn the_storage_interval_steps_by_five() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    state.settings.sensors.libre_hardware_monitor = true;
    state.settings.sensors.libre_hardware_monitor_storage = true;
    state
        .settings
        .sensors
        .libre_hardware_monitor_storage_interval = 60;
    let mut ui = on_page(state, ip_ui::Page::Settings, Fake::default());
    click(&mut ui, "Increase Storage Polling Interval");
    let interval = settings(&ui)
        .sensors
        .libre_hardware_monitor_storage_interval;
    assert_eq!(interval, 65);
}

/// The step of the move buttons, which their own button changes.
#[test]
fn the_position_steps_by_the_step_of_the_panel() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 0, 0)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    let at = |ui: &Ui| first_item(ui).base().map(|base| (base.x, base.y)).unwrap();
    click(&mut ui, "Increase Position X");
    click(&mut ui, "Increase Position Y");
    assert_eq!(at(&ui), (5, 5));
    click(&mut ui, "5 px");
    click(&mut ui, "Increase Position X");
    click(&mut ui, "Increase Position Y");
    assert_eq!(at(&ui), (15, 15));
}

/// Presses the left button on a button of the interface and keeps it down.
fn hold(ui: &mut Ui, label: &str) -> eframe::egui::Pos2 {
    let pos = ui.get_by_label(label).rect().center();
    ui.hover_at(pos);
    ui.drag_at(pos);
    ui.step();
    pos
}

/// One frame, `millis` after the last one.
fn after(ui: &mut Ui, millis: u32) {
    let now = ui.ctx.input(|input| input.time);
    ui.input_mut().time = Some(now + f64::from(millis) / 1000.0);
    ui.step();
}

fn let_go(ui: &mut Ui, pos: eframe::egui::Pos2) {
    ui.drop_at(pos);
    ui.step();
    ui.input_mut().time = None;
    ui.run();
}

#[test]
fn a_held_button_steps_at_once_and_then_repeats() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write_number(&mut ui, "Width", "100");
    let pos = hold(&mut ui, "Increase Width");
    assert_eq!(first(&ui).width, 101, "at the press");
    after(&mut ui, 400);
    assert_eq!(first(&ui).width, 101, "not before the delay");
    after(&mut ui, 150);
    for _ in 0..20 {
        after(&mut ui, 60);
    }
    assert_eq!(first(&ui).width, 122, "also past the length of a click");
    ui.hover_at(pos + eframe::egui::vec2(0.0, 100.0));
    after(&mut ui, 60);
    after(&mut ui, 60);
    assert_eq!(first(&ui).width, 122, "not while the pointer is away");
    let_go(&mut ui, pos);
    assert_eq!(first(&ui).width, 122);
    click(&mut ui, "Increase Width");
    assert_eq!(first(&ui).width, 123, "a short click is one step");
}

#[test]
fn a_held_button_stops_at_the_limit() {
    let dir = TempDir::new();
    let mut ui = detail(state(&dir, &["One"]), Fake::default());
    write_number(&mut ui, "Width", "3");
    let pos = hold(&mut ui, "Decrease Width");
    after(&mut ui, 550);
    for _ in 0..5 {
        after(&mut ui, 60);
    }
    let_go(&mut ui, pos);
    assert_eq!(first(&ui).width, 1);
}

/// Deletes what a field holds and stays in it.
fn empty(ui: &mut Ui, label: &str) {
    enter(ui, label);
    ui.key_press_modifiers(Modifiers::COMMAND, Key::A);
    ui.run();
    ui.key_press(Key::Backspace);
    ui.run();
}

/// DEDUCED from the source of WPF-UI 4.2.0, not observed: `ValidateInput` sets `Value` to
/// null on an empty box and `StepValue` takes `Value ?? 0`.
#[test]
fn an_empty_field_steps_from_zero_deduced_from_the_source() {
    let dir = TempDir::new();
    let mut ui = design(&dir, vec![text_at("a", 40, 2)]);
    click_row(&mut ui, "a", Modifiers::NONE);
    let x = |ui: &Ui| first_item(ui).base().map(|base| base.x).unwrap();
    empty(&mut ui, "Position X");
    click(&mut ui, "Increase Position X");
    assert_eq!(x(&ui), 5);
    for (stroke, expected) in [(Key::ArrowUp, 5), (Key::PageUp, 10)] {
        write_number(&mut ui, "Position X", "40");
        empty(&mut ui, "Position X");
        ui.key_press(stroke);
        ui.run();
        assert_eq!(x(&ui), expected, "{stroke:?}");
    }
}
