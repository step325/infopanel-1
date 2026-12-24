//! What a hotkey of a panel does, as `GlobalHotkeyService.ApplyHotkey`
//! (`GlobalHotkeyService.cs:248-324`). Deduced from the code. The original handles five
//! families; the other three are offered by our interface, so they are switched too.

#![allow(clippy::unwrap_used, clippy::panic)]

use ip_model::{Guid, Listed, PanelDevice, PanelDevices, PanelModel, Profile, read_settings};
use ip_platform::{SwitchError, switch_profile};

/// The panels of the settings written by .NET for the tests of `ip-model`.
fn panels() -> PanelDevices {
    let file =
        include_bytes!("../../ip-model/tests/data/oracle/config/settings_devices_custom.xml");
    read_settings(file).unwrap().devices
}

/// The identifier and profile of the first panel of a list.
fn first<M: PanelModel>(list: &[Listed<PanelDevice<M>>]) -> (String, Guid) {
    let device = list.iter().find_map(Listed::known).unwrap();
    (device.base.device_id.clone(), device.base.profile_guid)
}

fn target() -> Profile {
    Profile {
        guid: "aaaaaaaa-0000-0000-0000-000000000001".parse().unwrap(),
        ..Profile::default()
    }
}

macro_rules! switches {
    ($name:ident, $family:literal, $list:ident) => {
        #[test]
        fn $name() {
            let mut devices = panels();
            let (id, before) = first(&devices.$list);
            let profiles = [target()];
            let wanted = profiles[0].guid;
            assert_ne!(before, wanted);
            switch_profile(&mut devices, &profiles, $family, &id, wanted).unwrap();
            assert_eq!(first(&devices.$list), (id, wanted));
        }
    };
}

switches!(a_beada_panel_is_switched, "Beada", beada);
switches!(a_turing_panel_is_switched, "Turing", turing);
switches!(a_lian_li_panel_is_switched, "LianLi", lian_li);
switches!(
    a_thermalright_panel_is_switched,
    "Thermalright",
    thermalright
);
switches!(a_vmax_panel_is_switched, "Vmax", vmax);
switches!(a_thermaltake_panel_is_switched, "Thermaltake", thermaltake);
switches!(a_jl_panel_is_switched, "Jl", jl);
switches!(a_jonsbo_panel_is_switched, "Jonsbo", jonsbo);

#[test]
fn nothing_changes_without_the_profile_or_the_panel() {
    let mut devices = panels();
    let (id, _) = first(&devices.turing);
    let profiles = [target()];
    let wanted = profiles[0].guid;
    let untouched = devices.clone();
    let none = switch_profile(&mut devices, &[], "Turing", &id, wanted);
    assert_eq!(none, Err(SwitchError::NoProfile));
    for (family, panel) in [("Turing", "nobody"), ("Jl", id.as_str()), ("turing", &id)] {
        let found = switch_profile(&mut devices, &profiles, family, panel, wanted);
        assert_eq!(found, Err(SwitchError::NoDevice), "{family} {panel}");
    }
    assert_eq!(devices, untouched);
}
