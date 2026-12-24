//! The migrations of `ConfigModel`, with the two behaviors of the Lian Li one joined.
mod common;

use common::{guid, read, store};
use ip_model::{
    DeviceBase, HotkeyBinding, LianLiDevice, LianLiPanelModel, Listed, PanelDevice, Settings,
    TuringDevice, TuringPanelModel, read_settings,
};
use ip_store::{CURRENT_VERSION, fresh_settings, migrate_settings};

fn turing(id: &str, model: &str) -> TuringDevice {
    let base = DeviceBase {
        device_id: id.to_owned(),
        device_location: "Port_#0001".to_owned(),
        enabled: true,
        profile_guid: guid(1),
        brightness: 40,
        ..DeviceBase::default()
    };
    let mut device = TuringDevice {
        base,
        model: TuringPanelModel::from_xml(model),
        ..TuringDevice::default()
    };
    device.options.target_frame_rate = 24;
    device.options.jpeg_quality = 70;
    device
}

fn known<T>(list: &[Listed<T>]) -> Vec<&T> {
    list.iter().filter_map(Listed::known).collect()
}

fn hotkey(family: &str, id: &str) -> Listed<HotkeyBinding> {
    Listed::Known(HotkeyBinding {
        device_type: family.to_owned(),
        device_id: id.to_owned(),
        ..HotkeyBinding::default()
    })
}

/// Deduced from the code: a new installation has nothing to migrate.
#[test]
fn a_fresh_installation_starts_at_the_current_version() {
    let mut settings = fresh_settings();
    assert_eq!(settings.version, CURRENT_VERSION);
    assert_eq!(CURRENT_VERSION, 131);
    assert!(!migrate_settings(&mut settings));
}

/// Observed: current files written by .NET are left as they are.
#[test]
fn a_current_file_is_not_changed() {
    for name in ["settings.xml", "oracle/config/settings_custom.xml"] {
        let mut settings = read_settings(&common::model_data(name)).unwrap();
        settings.version = CURRENT_VERSION;
        let before = settings.clone();
        assert!(!migrate_settings(&mut settings), "{name}");
        assert_eq!(settings, before);
    }
}

#[test]
fn the_8_8_inch_turing_gets_its_model_before_version_131() {
    let id = r"USB\VID_1CBE&PID_0088\ABC";
    let mut settings = fresh_settings();
    settings.version = 130;
    for (id, model) in [
        (id, "REV_8INCH_USB"),
        (r"USB\VID_1CBE&PID_0046\A", "REV_8INCH_USB"),
    ] {
        settings
            .devices
            .turing
            .push(Listed::Known(turing(id, model)));
    }
    assert!(migrate_settings(&mut settings));
    assert_eq!(settings.version, 131);
    let models: Vec<_> = known(&settings.devices.turing)
        .iter()
        .map(|d| d.model.clone())
        .collect();
    assert_eq!(
        models,
        [TuringPanelModel::Usb88Inch, TuringPanelModel::Usb8Inch]
    );
}

#[test]
fn a_later_version_is_left_alone() {
    let mut settings = Settings {
        version: 200,
        ..Settings::default()
    };
    let id = r"USB\VID_1CBE&PID_0088\A";
    settings
        .devices
        .turing
        .push(Listed::Known(turing(id, "REV_8INCH_USB")));
    assert!(!migrate_settings(&mut settings));
    assert_eq!(settings.version, 200);
}

#[test]
fn a_lian_li_panel_configured_as_turing_changes_family() {
    let id = r"USB\VID_1CBE&PID_a092\X";
    let mut settings = fresh_settings();
    settings.multi_device.turing = true;
    settings.devices.turing = vec![Listed::Known(turing(id, "REV_92INCH_USB"))];
    settings.hotkey_bindings = vec![hotkey("Turing", id), hotkey("Turing", "other")];

    assert!(migrate_settings(&mut settings));

    assert!(settings.devices.turing.is_empty());
    let moved = known(&settings.devices.lian_li)[0];
    assert_eq!(moved.model, LianLiPanelModel::UniversalScreen92Inch);
    assert_eq!(moved.base, turing(id, "").base);
    assert_eq!(moved.options, turing(id, "").options);
    // As the Linux port does: the panel stays on and its hotkey still finds it.
    assert!(settings.multi_device.lian_li && !settings.multi_device.turing);
    let families: Vec<_> = known(&settings.hotkey_bindings)
        .iter()
        .map(|b| &b.device_type)
        .collect();
    assert_eq!(families, ["LianLi", "Turing"]);
}

/// The old model name of the Linux port, on an identifier that says nothing.
#[test]
fn the_linux_name_of_the_lian_li_moves_too() {
    let mut settings = fresh_settings();
    settings.devices.turing = vec![Listed::Known(turing("some id", "LIANLI_88INCH_USB"))];
    assert!(migrate_settings(&mut settings));
    let moved = known(&settings.devices.lian_li)[0];
    assert_eq!(moved.model, LianLiPanelModel::UniversalScreen88Inch);
}

/// `ConfigModel.LoadSettings`: what comes from the Turing list goes first and wins.
#[test]
fn a_panel_already_in_the_lian_li_list_is_not_doubled() {
    let id = r"USB\VID_1CBE&PID_A088\X";
    let mut settings = fresh_settings();
    let mut there: LianLiDevice = PanelDevice::default();
    there.base.device_id = id.to_lowercase();
    let mut other = there.clone();
    other.base.device_id = "another".to_owned();
    settings.devices.turing = vec![Listed::Known(turing(id, "REV_88INCH_USB"))];
    settings.devices.lian_li = vec![Listed::Known(there), Listed::Known(other)];

    assert!(migrate_settings(&mut settings));

    let ids: Vec<_> = known(&settings.devices.lian_li)
        .iter()
        .map(|d| &d.base.device_id)
        .collect();
    assert_eq!(ids, [id, "another"]);
}

/// Saves what was migrated, keeping the old file.
#[test]
fn the_upgrade_saves_the_settings_it_changed() {
    let (folder, store) = store();
    let mut old = fresh_settings();
    old.version = 120;
    store.save_settings(&old).unwrap();
    let before = read(folder.join("settings.xml"));
    let mut settings = store.load_settings().unwrap().value().unwrap();

    let done = store.upgrade(&mut settings).unwrap();

    assert!(done.changed);
    let saved = store.load_settings().unwrap().value().unwrap();
    assert_eq!(saved.version, 131);
    assert_eq!(read(folder.join("settings.xml.bak")), before);
    assert!(!store.upgrade(&mut settings).unwrap().changed);
}

/// Deduced: the two families save the same elements, so unknown ones move too.
#[test]
fn a_moved_panel_keeps_what_is_not_known() {
    let id = r"USB\VID_1CBE&PID_A088\X";
    let xml = format!(
        "<Settings><TuringPanelDevices><TuringPanelDevice><DeviceId>{}</DeviceId>\
         <Later>kept</Later></TuringPanelDevice></TuringPanelDevices></Settings>",
        id.replace('&', "&amp;")
    );
    let mut settings = read_settings(xml.as_bytes()).unwrap();
    assert!(migrate_settings(&mut settings));
    let written = String::from_utf8(ip_model::write_settings(&settings)).unwrap();
    let (_, lian_li) = written.split_once("<LianLiPanelDevice>").unwrap();
    assert!(lian_li.contains("<Later>kept</Later>"));
}
