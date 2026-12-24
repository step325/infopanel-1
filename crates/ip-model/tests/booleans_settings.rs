//! Each boolean of the settings, the panels and a profile lands in its own field. The
//! nearest test is `settings.rs::every_value_is_read`, which cannot tell them apart:
//! the oracle gives every boolean of a kind the same value.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::panic)]
mod common;
mod flags;

use common::text_of;
use flags::{booleans, flipped};
use ip_model::{Listed, Profile, Settings, read_profiles, read_settings};

type Toggle<T> = fn(&mut T);

fn known<T>(listed: &mut Listed<T>) -> &mut T {
    match listed {
        Listed::Known(value) => value,
        Listed::Opaque(opaque) => panic!("{opaque:?}"),
    }
}

/// Deduced from the names of the elements: flips one element at a time in a file of
/// .NET with every family of panels.
#[test]
fn the_booleans_of_the_settings_and_the_panels() {
    let flags: [(&str, usize, Toggle<Settings>); 28] = [
        ("IsPaneOpen", 0, |s| s.ui.is_pane_open ^= true),
        ("AutoStart", 0, |s| s.ui.auto_start ^= true),
        ("StartMinimized", 0, |s| s.ui.start_minimized ^= true),
        ("MinimizeToTray", 0, |s| s.ui.minimize_to_tray ^= true),
        ("CloseToMinimize", 0, |s| s.ui.close_to_minimize ^= true),
        ("ShowGridLines", 0, |s| s.editor.show_grid_lines ^= true),
        ("AutosaveEnabled", 0, |s| s.editor.autosave_enabled ^= true),
        ("LibreHardwareMonitor", 0, |s| {
            s.sensors.libre_hardware_monitor ^= true
        }),
        ("LibreHardwareMonitorStorage", 0, |s| {
            s.sensors.libre_hardware_monitor_storage ^= true;
        }),
        ("BeadaPanelMultiDeviceMode", 0, |s| {
            s.multi_device.beada ^= true
        }),
        ("TuringPanelMultiDeviceMode", 0, |s| {
            s.multi_device.turing ^= true
        }),
        ("LianLiPanelMultiDeviceMode", 0, |s| {
            s.multi_device.lian_li ^= true
        }),
        ("ThermalrightPanelMultiDeviceMode", 0, |s| {
            s.multi_device.thermalright ^= true
        }),
        ("ThermaltakePanelMultiDeviceMode", 0, |s| {
            s.multi_device.thermaltake ^= true
        }),
        ("JlPanelMultiDeviceMode", 0, |s| s.multi_device.jl ^= true),
        ("JonsboPanelMultiDeviceMode", 0, |s| {
            s.multi_device.jonsbo ^= true
        }),
        ("VmaxPanelMultiDeviceMode", 0, |s| {
            s.multi_device.vmax ^= true
        }),
        ("WebServer", 0, |s| s.web_server.enabled ^= true),
        ("ProgramSpecificPanelsEnabled", 0, |s| {
            s.program_specific_panels_enabled ^= true
        }),
        ("HideOtherProfilesWhenProgramSpecificShown", 0, |s| {
            s.hide_other_profiles_when_program_specific_shown ^= true;
        }),
        ("Enabled", 0, |s| {
            known(&mut s.devices.beada[0]).base.enabled ^= true
        }),
        ("Enabled", 1, |s| {
            known(&mut s.devices.turing[0]).base.enabled ^= true
        }),
        ("Enabled", 2, |s| {
            known(&mut s.devices.lian_li[0]).base.enabled ^= true
        }),
        ("Enabled", 3, |s| {
            known(&mut s.devices.thermalright[0]).base.enabled ^= true
        }),
        ("Enabled", 4, |s| {
            known(&mut s.devices.thermaltake[0]).base.enabled ^= true
        }),
        ("Enabled", 5, |s| {
            known(&mut s.devices.jl[0]).base.enabled ^= true
        }),
        ("Enabled", 6, |s| {
            known(&mut s.devices.jonsbo[0]).base.enabled ^= true
        }),
        ("Enabled", 7, |s| {
            known(&mut s.devices.vmax[0]).base.enabled ^= true
        }),
    ];
    let panel_flags: [(&str, usize, Toggle<Settings>); 2] = [
        ("FlickerFix", 0, |s| {
            known(&mut s.devices.thermalright[0]).options.flicker_fix ^= true;
        }),
        ("ScreenSwitch", 0, |s| {
            known(&mut s.devices.vmax[0]).options.screen_switch ^= true;
        }),
    ];
    let text = text_of("oracle/config/settings_devices_default.xml");
    assert_eq!(booleans(&text).len(), flags.len() + panel_flags.len());
    let read = |text: &str| read_settings(text.as_bytes()).map_err(|error| error.to_string());
    for (name, nth, toggle) in flags.iter().chain(&panel_flags) {
        let mut expected = read(&text);
        expected.iter_mut().for_each(toggle);
        assert_eq!(read(&flipped(&text, name, *nth)), expected, "{name} {nth}");
    }
}

/// Deduced: the booleans of a profile.
#[test]
fn the_booleans_of_a_profile() {
    let flags: [(&str, Toggle<Profile>); 8] = [
        ("Drag", |p| p.drag ^= true),
        ("Active", |p| p.active ^= true),
        ("Topmost", |p| p.topmost ^= true),
        ("Resize", |p| p.resize ^= true),
        ("StrictWindowMatching", |p| p.strict_window_matching ^= true),
        ("IsSelected", |p| p.is_selected ^= true),
        ("ShowFps", |p| p.show_fps ^= true),
        ("OpenGL", |p| p.open_gl ^= true),
    ];
    let text = text_of("oracle/config/profiles_default.xml");
    assert_eq!(booleans(&text).len(), flags.len());
    let read = |text: &str| read_profiles(text.as_bytes()).map_err(|error| error.to_string());
    for (name, toggle) in flags {
        let mut expected = read(&text);
        if let Ok(list) = &mut expected {
            toggle(known(&mut list.profiles[0]));
        }
        assert_eq!(read(&flipped(&text, name, 0)), expected, "{name}");
    }
}
