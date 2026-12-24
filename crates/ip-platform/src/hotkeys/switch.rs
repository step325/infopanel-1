//! The change of the profile of a panel (`GlobalHotkeyService.cs:248-324`).

use ip_model::{Guid, Listed, PanelDevice, PanelDevices, PanelModel, Profile};
use thiserror::Error;

/// Why a hotkey changed nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SwitchError {
    /// The profile is not in the list.
    #[error("the profile of the hotkey is not there")]
    NoProfile,
    /// No panel of that family has that identifier, or the family has no hotkeys.
    #[error("the panel of the hotkey is not there")]
    NoDevice,
}

/// Gives the first panel with this identifier the profile. True if there is one.
fn give<M: PanelModel>(list: &mut [Listed<PanelDevice<M>>], id: &str, profile: Guid) -> bool {
    let found = list.iter_mut().find_map(|listed| match listed {
        Listed::Known(device) if device.base.device_id == id => Some(device),
        _ => None,
    });
    found
        .map(|device| device.base.profile_guid = profile)
        .is_some()
}

/// Shows `profile` on the panel: only its settings change, which the caller saves as it
/// does with the others. The place of the panel is not looked at, as in the original.
/// That handles the first five families; the interface offers a hotkey for all eight, so
/// all eight are switched.
pub fn switch_profile(
    devices: &mut PanelDevices,
    profiles: &[Profile],
    device_type: &str,
    device_id: &str,
    profile: Guid,
) -> Result<(), SwitchError> {
    if !profiles.iter().any(|listed| listed.guid == profile) {
        return Err(SwitchError::NoProfile);
    }
    let done = match device_type {
        "Beada" => give(&mut devices.beada, device_id, profile),
        "Turing" => give(&mut devices.turing, device_id, profile),
        "LianLi" => give(&mut devices.lian_li, device_id, profile),
        "Thermalright" => give(&mut devices.thermalright, device_id, profile),
        "Vmax" => give(&mut devices.vmax, device_id, profile),
        "Thermaltake" => give(&mut devices.thermaltake, device_id, profile),
        "Jl" => give(&mut devices.jl, device_id, profile),
        "Jonsbo" => give(&mut devices.jonsbo, device_id, profile),
        _ => false,
    };
    if done {
        Ok(())
    } else {
        Err(SwitchError::NoDevice)
    }
}
