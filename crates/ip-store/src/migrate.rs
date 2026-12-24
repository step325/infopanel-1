//! What `ConfigModel` changes in the settings of older versions when it loads them.

use std::mem::take;

use ip_model::{LianLiDevice, LianLiPanelModel, Listed, Settings, TuringDevice, TuringPanelModel};

/// The version of the data folder this program writes.
pub const CURRENT_VERSION: i32 = 131;

/// The settings of a new installation. [`Settings::default`] stands for a file without
/// a version, the oldest one, and is not to be used for that.
pub fn fresh_settings() -> Settings {
    Settings {
        version: CURRENT_VERSION,
        ..Settings::default()
    }
}

/// The model the Linux port gave the Lian Li panel when it was in the Turing family.
const OLD_LINUX_MODEL: &str = "LIANLI_88INCH_USB";

/// The four hexadecimal digits at the start of `text`, and what follows.
fn hex(text: &str) -> Option<(u16, &str)> {
    let digits = text.get(..4)?;
    let all_hex = digits.bytes().all(|byte| byte.is_ascii_hexdigit());
    let number = u16::from_str_radix(digits, 16).ok().filter(|_| all_hex)?;
    Some((number, &text[4..]))
}

/// The first `VID_xxxx&PID_xxxx` of a device identifier.
fn usb_ids(id: &str) -> Option<(u16, u16)> {
    let after = id
        .match_indices("VID_")
        .map(|(at, found)| &id[at + found.len()..]);
    let mut ids = after.filter_map(|text| {
        let (vendor, rest) = hex(text)?;
        let (product, _) = hex(rest.strip_prefix("&PID_")?)?;
        Some((vendor, product))
    });
    ids.next()
}

/// The Lian Li model of a panel configured in the Turing list, if it is one.
fn lian_li_model(device: &TuringDevice) -> Option<LianLiPanelModel> {
    let by_id = usb_ids(&device.base.device_id).and_then(|ids| match ids {
        (0x1cbe, 0xa088) => Some(LianLiPanelModel::UniversalScreen88Inch),
        (0x1cbe, 0xa092) => Some(LianLiPanelModel::UniversalScreen92Inch),
        (0x1cbe, 0xa068) => Some(LianLiPanelModel::HydroShiftIIOledCurve),
        (0x1cbe, 0xa034) => Some(LianLiPanelModel::HydroShiftIILcd),
        _ => None,
    });
    let old = matches!(&device.model, TuringPanelModel::Unknown(name) if name == OLD_LINUX_MODEL);
    by_id.or_else(|| old.then_some(LianLiPanelModel::UniversalScreen88Inch))
}

/// Takes the Lian Li panels out of the Turing list.
fn moved_out(settings: &mut Settings) -> Vec<LianLiDevice> {
    let mut moved = Vec::new();
    settings.devices.turing.retain(|listed| {
        let Some(device) = listed.known() else {
            return true;
        };
        let Some(model) = lian_li_model(device) else {
            return true;
        };
        // The two families save the same elements, unknown ones included.
        moved.push(LianLiDevice {
            base: device.base.clone(),
            model,
            options: device.options.clone(),
            layout: device.layout.clone(),
        });
        false
    });
    moved
}

/// Adds the panels of the Lian Li list after the moved ones, unless already there.
fn merge(moved: Vec<LianLiDevice>, list: &mut Vec<Listed<LianLiDevice>>) {
    let present = take(list);
    list.extend(moved.into_iter().map(Listed::Known));
    for listed in present {
        let doubled = listed.known().is_some_and(|device| {
            let id = &device.base.device_id;
            let mut known = list.iter().filter_map(Listed::known);
            !id.is_empty() && known.any(|other| other.base.device_id.eq_ignore_ascii_case(id))
        });
        if !doubled {
            list.push(listed);
        }
    }
}

/// What the Linux port also does: the hotkeys and the switches follow the panel. The
/// Lian Li family is switched on only for a panel that was running, so that none lights
/// up by itself.
fn follow(settings: &mut Settings, moved: &[LianLiDevice]) {
    for listed in &mut settings.hotkey_bindings {
        let Listed::Known(binding) = listed else {
            continue;
        };
        let was_moved = moved.iter().any(|d| d.base.device_id == binding.device_id);
        if binding.device_type == "Turing" && was_moved {
            "LianLi".clone_into(&mut binding.device_type);
        }
    }
    if settings.multi_device.turing && moved.iter().any(|device| device.base.enabled) {
        settings.multi_device.lian_li = true;
    }
    if settings.devices.turing.is_empty() {
        settings.multi_device.turing = false;
    }
}

fn move_lian_li(settings: &mut Settings) {
    let moved = moved_out(settings);
    merge(moved.clone(), &mut settings.devices.lian_li);
    if !moved.is_empty() {
        follow(settings, &moved);
    }
}

/// `Upgrade_File_Structure_For_1_3_1`; its second case changes nothing.
fn rename_turing_models(settings: &mut Settings) {
    for listed in &mut settings.devices.turing {
        let Listed::Known(device) = listed else {
            continue;
        };
        let small = device.model == TuringPanelModel::Usb8Inch;
        if small && device.base.device_id.starts_with(r"USB\VID_1CBE&PID_0088\") {
            device.model = TuringPanelModel::Usb88Inch;
        }
    }
}

/// Brings loaded settings to the current form, and says whether anything changed. The
/// files of version 114 also need [`crate::Store::upgrade`].
pub fn migrate_settings(settings: &mut Settings) -> bool {
    let before = settings.clone();
    move_lian_li(settings);
    if settings.version < CURRENT_VERSION {
        rename_turing_models(settings);
        settings.version = CURRENT_VERSION;
    }
    *settings != before
}
