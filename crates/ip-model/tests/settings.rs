//! `settings.xml`.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used, clippy::panic)]
mod common;

use common::{data, forget_settings as forget, text_of};
use ip_model::{FileFormat, Listed, ModelError, Settings, read_settings, write_settings};

fn load(name: &str) -> Settings {
    read_settings(&data(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn text(settings: &Settings) -> String {
    String::from_utf8(write_settings(settings)).unwrap()
}

/// Observed: the sample of the Linux port, which has a panel device, and the oracle.
#[test]
fn settings_files_are_kept_byte_for_byte() {
    for name in [
        "default",
        "custom",
        "texts",
        "devices_default",
        "devices_custom",
    ] {
        let path = format!("oracle/config/settings_{name}.xml");
        assert_eq!(write_settings(&load(&path)), data(&path), "{path}");
    }
    assert_eq!(write_settings(&load("settings.xml")), data("settings.xml"));
}

/// Observed: new settings are those of .NET, with the empty lists of devices.
#[test]
fn new_settings_are_written_as_dotnet_writes_them() {
    let new = Settings::default();
    assert!(!new.format.bom);
    assert_eq!((new.version, new.ui.ui_width), (114, 1300.0));
    let written = text(&forget(new, FileFormat::windows()));
    assert_eq!(written, text_of("oracle/config/settings_default.xml"));
}

/// Observed: every value of the oracle's `Values.cs` is read where it belongs.
#[test]
fn every_value_is_read() {
    let read = load("oracle/config/settings_custom.xml");
    let ui = &read.ui;
    assert_eq!(
        (ui.ui_width, ui.ui_height, ui.ui_scale),
        (1854.5, 1011.25, 1.1)
    );
    assert_eq!(
        (ui.app_theme, ui.auto_start_delay, ui.close_to_minimize),
        (0, 12, true)
    );
    let editor = &read.editor;
    assert_eq!(
        (editor.grid_lines_spacing, editor.autosave_idle_seconds),
        (12.5, 500)
    );
    assert_eq!(editor.grid_lines_color, "#FF112233");
    assert_eq!(read.sensors.libre_hardware_monitor_storage_interval, 300);
    assert!(read.multi_device.beada && read.multi_device.vmax);
    let server = &read.web_server;
    assert_eq!(
        (server.listen_ip.as_str(), server.listen_port),
        ("0.0.0.0", 10001)
    );
    assert_eq!((server.enabled, server.refresh_rate), (true, 1000));
    assert_eq!(
        (read.target_frame_rate, read.target_graph_update_rate),
        (60, 100)
    );
    let stopwatch = &read.stopwatch;
    assert_eq!(stopwatch.start.modifiers, "Control Shift");
    assert_eq!(
        (stopwatch.stop.key.as_str(), stopwatch.reset.key.as_str()),
        ("Next", "NumPad0")
    );
    assert!(read.program_specific_panels_enabled);
    assert!(!read.hide_other_profiles_when_program_specific_shown);
    let written = text(&forget(read, FileFormat::windows()));
    assert_eq!(written, text_of("oracle/config/settings_custom.xml"));
}

/// Observed: documents written by hand, against what .NET saves after reading them.
#[test]
fn hand_written_settings_are_read_as_dotnet_reads_them() {
    let cases = [
        "no_elements",
        "any_order",
        "devices_no_elements",
        "devices_setters",
        "devices_vmax_bounds",
    ];
    for case in cases {
        let read = load(&format!("oracle/config/read_settings_{case}.in.xml"));
        let expected = text_of(&format!("oracle/config/read_settings_{case}.out.xml"));
        assert_eq!(text(&forget(read, FileFormat::unix())), expected, "{case}");
    }
}

/// Observed: .NET refuses the file, and the program then tries the backup.
#[test]
fn a_value_dotnet_refuses_is_an_error() {
    let refused = read_settings(&data("oracle/config/read_settings_bad_float.in.xml"));
    assert!(
        matches!(refused, Err(ModelError::Content(_))),
        "{refused:?}"
    );
    let other = read_settings(&data("profiles.xml"));
    assert_eq!(other, Err(ModelError::WrongRoot("ArrayOfProfile".into())));
}

/// Deduced: on the sample of the Linux port, only what was changed is written anew.
#[test]
fn only_what_is_changed_differs() {
    let mut settings = load("settings.xml");
    assert!(settings.multi_device.thermalright);
    assert_eq!((settings.version, settings.ui.app_theme), (131, 1));
    settings.ui.ui_width = 1000.0;
    settings.web_server.enabled = true;
    let device = match &mut settings.devices.thermalright[0] {
        Listed::Known(device) => device,
        Listed::Opaque(opaque) => panic!("{opaque:?}"),
    };
    device.base.brightness = 40;
    device.options.flicker_fix = true;
    let original = text_of("settings.xml");
    let expected = original
        .replace("<UiWidth>1854<", "<UiWidth>1000<")
        .replace("<WebServer>false<", "<WebServer>true<")
        .replace("<Brightness>100<", "<Brightness>40<")
        .replace(
            "<JpegQuality>95</JpegQuality>\n",
            "<JpegQuality>95</JpegQuality>\n      <FlickerFix>true</FlickerFix>\n",
        );
    assert_eq!(text(&settings), expected);
}

/// Deduced from `ConfigModel.LoadSettings`, which is not run by the oracle.
#[test]
fn the_autosave_delay_is_clamped_only_on_request() {
    let mut settings = load("oracle/config/settings_custom.xml");
    settings.normalize();
    assert_eq!(settings.editor.autosave_idle_seconds, 60);
    settings.editor.autosave_idle_seconds = 0;
    settings.normalize();
    assert_eq!(settings.editor.autosave_idle_seconds, 1);
}

/// Ours, not of the C# program, which ignores an element it does not know: the address of
/// an external LibreHardwareMonitor is written only when one is set.
#[test]
fn the_external_hardware_monitor_is_written_only_when_set() {
    let mut settings = Settings::default();
    let written = text(&settings);
    assert!(!written.contains("LibreHardwareMonitorExternal"));
    settings.sensors.libre_hardware_monitor_external = Some("127.0.0.1:8085".to_owned());
    let written = text(&settings);
    let element = "<LibreHardwareMonitorExternal>127.0.0.1:8085</LibreHardwareMonitorExternal>";
    assert!(written.contains(element), "{written}");
    let read = read_settings(written.as_bytes()).unwrap();
    assert_eq!(read.sensors, settings.sensors);
}
