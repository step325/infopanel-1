//! What the settings ask of the panels.

// The devices have fields that are kept of the file: they are changed, not built.
#![allow(clippy::field_reassign_with_default)]

use std::collections::HashSet;

use ip_frame::Rotation;
use ip_model::{
    Guid, LcdRotation, Listed, Settings, ThermalrightDevice, ThermalrightPanelModel, TuringDevice,
    TuringPanelModel, VmaxDevice,
};
use ip_panels::ms9132::Ms9132Kind;
use ip_panels::turing_serial::TuringSerialModel;
use ip_ui::{PanelFamily, PanelKey};

use super::{Spec, entries};

mod families;

const PROFILE: Guid = Guid::from_bytes([7; 16]);

fn known() -> HashSet<Guid> {
    HashSet::from([PROFILE])
}

fn turing(model: TuringPanelModel, id: &str, place: &str) -> Listed<TuringDevice> {
    let mut device = TuringDevice::default();
    device.model = model;
    device.base.device_id = id.to_owned();
    device.base.device_location = place.to_owned();
    device.base.enabled = true;
    device.base.profile_guid = PROFILE;
    Listed::Known(device)
}

/// 05-02, 05-10: a panel runs when the switch of its family and its own are on.
#[test]
fn a_panel_runs_with_both_switches_on() {
    let mut settings = Settings::default();
    let device = turing(TuringPanelModel::Turing35, "a", "COM3");
    settings.devices.turing.push(device);
    let enabled = |settings: &Settings| entries(settings, &known())[0].enabled;
    assert!(!enabled(&settings), "the family is off");
    settings.multi_device.turing = true;
    assert!(enabled(&settings));
    if let Listed::Known(device) = &mut settings.devices.turing[0] {
        device.base.enabled = false;
    }
    assert!(!enabled(&settings), "the panel is off");
}

/// 05-21: the saved model chooses the USB or the serial driver; 05-22: one with
/// neither is not to be tried.
#[test]
fn the_model_chooses_the_driver() {
    let mut settings = Settings::default();
    let list = &mut settings.devices.turing;
    list.push(turing(TuringPanelModel::Turing35, "a", "COM3"));
    list.push(turing(TuringPanelModel::Usb88Inch, "b", "Port_1"));
    list.push(turing(TuringPanelModel::Xuanfang35, "c", "COM4"));
    let specs: Vec<Spec> = entries(&settings, &known())
        .into_iter()
        .map(|entry| entry.spec)
        .collect();
    let serial = Spec::TuringSerial {
        model: TuringSerialModel::Turing35,
        id: "a".to_owned(),
        port: "COM3".to_owned(),
    };
    assert_eq!(specs[0], serial);
    assert!(matches!(&specs[1], Spec::TuringUsb { model, .. } if model.product == 0x88));
    assert!(matches!(&specs[2], Spec::Unsupported(_)));
}

/// 05-12, 06-18, 05-14, 05-15: the choices that change while the panel runs.
#[test]
fn what_changes_while_a_panel_runs_is_apart_from_what_builds_its_driver() {
    let mut settings = Settings::default();
    settings.target_frame_rate = 24;
    let device = turing(TuringPanelModel::Turing35, "a", "COM3");
    settings.devices.turing.push(device);
    let before = entries(&settings, &known()).remove(0);
    // A serial panel follows the frame rate of the settings (`TST:175`).
    assert_eq!(before.live.settings.target_fps, 24);
    assert_eq!(before.live.profile, Some(PROFILE));
    if let Listed::Known(device) = &mut settings.devices.turing[0] {
        device.base.rotation = LcdRotation::Rotate270;
        device.base.brightness = 40;
        device.base.profile_guid = Guid::from_bytes([9; 16]);
    }
    let after = entries(&settings, &known()).remove(0);
    assert_eq!(after.spec, before.spec);
    assert_eq!(after.identity, before.identity);
    assert_eq!(after.live.settings.rotation, Rotation::Deg270);
    assert_eq!(after.live.settings.brightness, 40);
    assert_eq!(after.live.profile, None, "no such profile: nothing drawn");
}

/// 06-06, 06-30: two HID panels share their identifier and are told apart by
/// their place; other panels are one for each identifier.
#[test]
fn the_same_panel_saved_twice_is_one_panel() {
    let mut settings = Settings::default();
    let mut hid = ThermalrightDevice::default();
    hid.model = ThermalrightPanelModel::TrofeoVision;
    hid.base.device_id = r"HID\VID_0416&PID_5302".to_owned();
    hid.base.device_location = "path-1".to_owned();
    let mut other = hid.clone();
    other.base.device_location = "path-2".to_owned();
    let list = &mut settings.devices.thermalright;
    list.extend([Listed::Known(hid), Listed::Known(other)]);
    let mut vmax = VmaxDevice::default();
    vmax.base.device_id = r"USB\VID_345F&PID_9132\AB".to_owned();
    let mut again = vmax.clone();
    again.base.device_id = vmax.base.device_id.to_lowercase();
    again.base.device_location = "elsewhere".to_owned();
    let list = &mut settings.devices.vmax;
    list.extend([Listed::Known(vmax), Listed::Known(again)]);
    let found = entries(&settings, &known());
    assert_ne!(found[0].identity, found[1].identity);
    assert_eq!(found[2].identity, found[3].identity);
    assert!(matches!(
        found[2].spec,
        Spec::Bridge {
            kind: Ms9132Kind::Vmax46,
            ..
        }
    ));
    let key = PanelKey::new(
        PanelFamily::Thermalright,
        r"HID\VID_0416&PID_5302",
        "path-2",
    );
    assert_eq!(found[1].key, key);
}
