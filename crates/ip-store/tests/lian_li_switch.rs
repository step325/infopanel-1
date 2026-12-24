//! The switch of the Lian Li family after its panels leave the Turing list. A file of
//! its own because `migrations.rs`, whose cases are the nearest, is full.

use ip_model::{LianLiDevice, Listed, PanelDevice, Settings, TuringDevice};
use ip_store::{fresh_settings, migrate_settings};

/// Settings with a Lian Li panel still in the Turing list.
fn settings(family_on: bool, panel_on: bool) -> Settings {
    let mut device = TuringDevice::default();
    device.base.device_id = r"USB\VID_1CBE&PID_A088\X".to_owned();
    device.base.enabled = panel_on;
    let mut settings = fresh_settings();
    settings.multi_device.turing = family_on;
    settings.devices.turing = vec![Listed::Known(device)];
    settings
}

/// A panel that was off, one way or the other, does not light up by itself. The C#
/// program leaves the switch as the file has it (`ConfigModel.cs:762`).
#[test]
fn a_panel_that_was_off_stays_off() {
    let mut family_off = settings(false, true);
    assert!(migrate_settings(&mut family_off));
    assert!(!family_off.multi_device.lian_li);

    let mut panel_off = settings(true, false);
    let mut other: LianLiDevice = PanelDevice::default();
    other.base.device_id = "another".to_owned();
    other.base.enabled = true;
    panel_off.devices.lian_li = vec![Listed::Known(other)];
    assert!(migrate_settings(&mut panel_off));
    assert!(!panel_off.multi_device.lian_li);
}

#[test]
fn a_switch_already_on_stays_on() {
    let mut settings = settings(false, false);
    settings.multi_device.lian_li = true;
    assert!(migrate_settings(&mut settings));
    assert!(settings.multi_device.lian_li);
}
