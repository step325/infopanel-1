//! Every control of the settings page and the setting it changes.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{Fake, TempDir, choose, click, on_page, settings, settings_page, shows, state};
use common::{told, write_number};
use eframe::egui;
use egui_kittest::kittest::Queryable;
use ip_model::Settings;
use ip_ui::{Change, Page};

type Flag = fn(&Settings) -> bool;

#[test]
fn every_switch_changes_its_setting() {
    let switches: [(&str, Flag); 10] = [
        ("Run on startup", |s| s.ui.auto_start),
        ("Autosave", |s| s.editor.autosave_enabled),
        ("Minimize to tray", |s| s.ui.minimize_to_tray),
        ("Start minimised", |s| s.ui.start_minimized),
        ("Close to minimize", |s| s.ui.close_to_minimize),
        ("Show grid lines", |s| s.editor.show_grid_lines),
        ("Enable program-specific panels", |s| {
            s.program_specific_panels_enabled
        }),
        ("Enable LibreHardwareMonitor", |s| {
            s.sensors.libre_hardware_monitor
        }),
        ("Storage Monitoring", |s| {
            s.sensors.libre_hardware_monitor_storage
        }),
        ("Enable webserver", |s| s.web_server.enabled),
    ];
    for (label, value) in switches {
        let dir = TempDir::new();
        let mut ui = settings_page(&dir, Fake::default());
        let before = value(settings(&ui));
        click(&mut ui, label);
        assert_eq!(value(settings(&ui)), !before, "{label}");
        assert_eq!(told(&ui), [Change::Settings], "{label}");
    }
}

#[test]
fn looking_at_the_page_changes_nothing_even_out_of_the_limits() {
    let dir = TempDir::new();
    let mut state = state(&dir, &["One"]);
    let settings = &mut state.settings;
    settings.target_frame_rate = 500;
    settings.target_graph_update_rate = 37;
    settings.sensors.libre_hardware_monitor_storage_interval = 0;
    settings.ui.auto_start = true;
    settings.ui.auto_start_delay = -4;
    settings.editor.grid_lines_spacing = 1.0;
    settings.editor.selected_item_color = "#nonsense".to_owned();
    settings.web_server.listen_port = 4242;
    settings.web_server.listen_ip = "10.9.8.7".to_owned();
    let before = settings.clone();
    let mut ui = on_page(state, Page::Settings, Fake::default());
    ui.run_steps(3);
    assert_eq!(&ui.state().state().settings, &before);
    assert!(told(&ui).is_empty());
}

#[test]
fn rows_appear_with_the_switch_they_belong_to() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    let hide = "Hide other profiles when program-specific panel is shown";
    assert!(!shows(&ui, "Startup delay (secs):"));
    assert!(!shows(&ui, "Autosave after (secs):"));
    assert!(!shows(&ui, hide));
    for switch in [
        "Run on startup",
        "Autosave",
        "Enable program-specific panels",
    ] {
        click(&mut ui, switch);
    }
    assert!(shows(&ui, "Startup delay (secs):"));
    assert!(shows(&ui, "Autosave after (secs):"));
    click(&mut ui, hide);
    assert!(!settings(&ui).hide_other_profiles_when_program_specific_shown);
    assert!(shows(&ui, "Storage Polling Interval"));
    assert!(shows(&ui, "Grid spacing in px"));
    click(&mut ui, "Show grid lines");
    assert!(!shows(&ui, "Grid spacing in px"));
    click(&mut ui, "Enable LibreHardwareMonitor");
    for hidden in [
        "Storage Monitoring",
        "Storage Polling Interval",
        "Check Status",
    ] {
        assert!(!shows(&ui, hidden), "{hidden}");
    }
}

#[test]
fn the_theme_is_applied_at_once() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    assert_eq!(ui.ctx.theme(), egui::Theme::Dark);
    choose(&mut ui, "App theme", "Light");
    assert_eq!(settings(&ui).ui.app_theme, 0);
    assert_eq!(ui.ctx.theme(), egui::Theme::Light);
}

#[test]
fn the_scale_zooms_the_interface() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    choose(&mut ui, "UI Scale", "120%");
    ui.run();
    assert_eq!(settings(&ui).ui.ui_scale, 1.2);
    assert_eq!(ui.ctx.zoom_factor(), 1.2);
}

#[test]
fn the_numbers_keep_the_limits_of_the_original() {
    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    click(&mut ui, "Run on startup");
    click(&mut ui, "Autosave");
    for (field, typed) in [
        ("Startup delay (secs):", "-3"),
        ("Autosave after (secs):", "90"),
        ("Grid spacing in px", "1"),
        ("Storage Polling Interval", "900"),
    ] {
        write_number(&mut ui, field, typed);
    }
    let settings = settings(&ui);
    assert_eq!(settings.ui.auto_start_delay, 0);
    assert_eq!(settings.editor.autosave_idle_seconds, 60);
    assert_eq!(settings.editor.grid_lines_spacing, 5.0);
    let interval = settings.sensors.libre_hardware_monitor_storage_interval;
    assert_eq!(interval, 300);
}

/// Both rates are sliders: each step is told at once, so that the program can apply it
/// without a restart.
#[test]
fn moving_a_rate_slider_changes_it_and_tells_the_program() {
    use egui::accesskit::Role;

    let dir = TempDir::new();
    let mut ui = settings_page(&dir, Fake::default());
    type Rate = fn(&Settings) -> i32;
    let rates: [(&str, Rate, i32); 2] = [
        ("Target Frame Rate", |s| s.target_frame_rate, 1),
        (
            "Target graph update rate (ms)",
            |s| s.target_graph_update_rate,
            100,
        ),
    ];
    for (label, value, step) in rates {
        let before = value(settings(&ui));
        ui.get_by_role_and_label(Role::Slider, label).focus();
        ui.run();
        ui.key_press(egui::Key::ArrowRight);
        ui.run();
        assert_eq!(value(settings(&ui)), before + step, "{label}");
    }
    assert!(told(&ui).contains(&Change::Settings));
}
