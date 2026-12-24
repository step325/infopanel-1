//! The buttons of a numeric field and PageUp/PageDown, as the `NumberBox` of the original
//! (WPF-UI 4.2.0: buttons inline, `LargeChange` 10 unless the `.xaml` says). Nearest:
//! `number_arrows.rs`, about Up and Down.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Key, Modifiers};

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
