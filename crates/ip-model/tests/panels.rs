//! The saved configuration of the panels, inside `settings.xml`.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used, clippy::panic)]
mod common;

use common::{data, forget_settings, text_of};
use ip_model::{
    DisplayMask, FileFormat, Guid, JonsboPanelModel, LcdRotation, LianLiPanelModel, Listed,
    PanelDevice, PanelDevices, PanelModel, Settings, ThermalrightPanelModel, VmaxPanelModel,
    read_settings, write_settings,
};

fn load(name: &str) -> Settings {
    let path = format!("oracle/config/{name}.xml");
    read_settings(&data(&path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The only device of a list.
fn one<M: PanelModel>(devices: &[Listed<PanelDevice<M>>]) -> &PanelDevice<M> {
    assert_eq!(devices.len(), 1);
    devices[0].known().unwrap()
}

/// Observed: `Devices.Custom` of the oracle, one device of each family.
#[test]
fn every_device_value_is_read() {
    let devices = load("settings_devices_custom").devices;
    let beada = one(&devices.beada);
    assert_eq!(beada.base.device_location, "1.4");
    assert_eq!(beada.model.as_xml(), "Model6S");
    let guid: Guid = "b1480583-5510-4f08-9ecb-acc427ab1afe".parse().unwrap();
    assert_eq!((beada.base.enabled, beada.base.profile_guid), (true, guid));
    assert_eq!(beada.base.rotation, LcdRotation::Rotate90);
    assert_eq!(beada.base.brightness, 75);
    let turing = one(&devices.turing);
    assert_eq!(turing.model.as_xml(), "REV_88INCH_USB");
    let stream = &turing.options;
    assert_eq!((stream.target_frame_rate, stream.jpeg_quality), (24, 70));
    let lian_li = one(&devices.lian_li);
    assert_eq!(lian_li.model, LianLiPanelModel::HydroShiftIILcd);
    assert_eq!(lian_li.base.device_id, "lianli <1> & \"co\"");
    let thermalright = one(&devices.thermalright);
    assert_eq!(thermalright.model, ThermalrightPanelModel::LC5);
    let options = &thermalright.options;
    assert_eq!(options.display_mask, DisplayMask::RoundedLeft);
    assert!(options.flicker_fix);
    assert_eq!(options.stream.jpeg_quality, 80);
}

/// Observed: the families after the first four.
#[test]
fn every_value_of_the_other_families_is_read() {
    let devices = load("settings_devices_custom").devices;
    assert_eq!(one(&devices.thermaltake).options.jpeg_quality, 60);
    assert_eq!(one(&devices.jl).base.device_location, "COM5");
    assert_eq!(one(&devices.jonsbo).model, JonsboPanelModel::DS339);
    let vmax = one(&devices.vmax);
    assert_eq!(vmax.model, VmaxPanelModel::Unidentified);
    assert!(!vmax.options.screen_switch);
    assert_eq!(vmax.options.stream.target_frame_rate, 30);
    assert_eq!(vmax.base.brightness, 42);
}

/// Observed: the typed values alone give back what .NET wrote, new devices included.
#[test]
fn devices_are_written_as_dotnet_writes_them() {
    let new = Settings {
        devices: PanelDevices {
            beada: vec![Listed::Known(PanelDevice::default())],
            turing: vec![Listed::Known(PanelDevice::default())],
            lian_li: vec![Listed::Known(PanelDevice::default())],
            thermalright: vec![Listed::Known(PanelDevice::default())],
            thermaltake: vec![Listed::Known(PanelDevice::default())],
            jl: vec![Listed::Known(PanelDevice::default())],
            jonsbo: vec![Listed::Known(PanelDevice::default())],
            vmax: vec![Listed::Known(PanelDevice::default())],
        },
        ..Settings::default()
    };
    let custom = load("settings_devices_custom");
    for (settings, name) in [(new, "default"), (custom, "custom")] {
        let written = write_settings(&forget_settings(settings, FileFormat::windows()));
        let expected = text_of(&format!("oracle/config/settings_devices_{name}.xml"));
        assert_eq!(String::from_utf8(written).unwrap(), expected, "{name}");
    }
}

/// Observed: .NET takes the old name for the new one and saves the new one. Deduced
/// from the decision on faithful writing: an untouched file keeps the old one.
#[test]
fn the_old_name_of_trofeo_vision_is_changed_only_on_request() {
    let mut settings = load("read_settings_devices_old_name.in");
    let model = |settings: &Settings| one(&settings.devices.thermalright).model.clone();
    assert_eq!(model(&settings), ThermalrightPanelModel::TrofeoVision686);
    settings.normalize();
    assert_eq!(model(&settings), ThermalrightPanelModel::TrofeoVision);
    let written = write_settings(&forget_settings(settings, FileFormat::unix()));
    let expected = text_of("oracle/config/read_settings_devices_old_name.out.xml");
    assert_eq!(String::from_utf8(written).unwrap(), expected);
}

/// Observed: .NET ignores a stranger in a list and an element a device lacks. Deduced:
/// both are kept here.
#[test]
fn what_is_unknown_in_a_list_or_a_device_is_kept() {
    let settings = load("read_settings_devices_unknown_elements.in");
    let beada = &settings.devices.beada;
    assert!(matches!(beada[0], Listed::Opaque(_)));
    let device = beada[1].known().unwrap();
    assert_eq!(
        (device.base.brightness, device.model.as_xml()),
        (10, "Model99")
    );
    let written = String::from_utf8(write_settings(&settings)).unwrap();
    assert!(written.contains("<Stranger />"));
    assert!(written.contains("<TargetFrameRate>20</TargetFrameRate>"));
}
