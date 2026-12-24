//! Whether a found panel is a saved one, by the `IsMatching` of each family (observed
//! with `tools/oracle/ui-pages`). The rank orders the rules, the strongest first.

use ip_model::DeviceBase;

use crate::{FoundPanel, PanelFamily};

/// The place without the hubs behind it (`DevicePort`).
fn port(location: &str) -> &str {
    location.split('.').next().unwrap_or_default()
}

/// The rules on the identifier and the place of `BeadaPanel`, Thermalright and
/// Thermaltake.
fn by_place(
    family: PanelFamily,
    saved: &DeviceBase,
    model: bool,
    found: &FoundPanel,
) -> Option<u8> {
    let id = &found.device_id;
    if saved.device_id != *id {
        return None;
    }
    let same_port = port(&saved.device_location) == port(&found.location);
    let same_location = saved.device_location == found.location;
    // Thermalright alone excludes the HID ones, which share their identifier.
    let hid = id.get(..4).is_some_and(|p| p.eq_ignore_ascii_case(r"HID\"));
    let by_id = match family {
        PanelFamily::Beada => true,
        PanelFamily::Thermalright => !hid,
        _ => false,
    };
    match (same_location && model, same_port && model) {
        (true, _) => Some(1),
        (_, true) => Some(2),
        _ if same_port => Some(3),
        _ if same_location => Some(4),
        _ => by_id.then_some(5),
    }
}

/// How strongly `found` is the saved panel; `None` if it is not.
pub(super) fn rank(
    family: PanelFamily,
    saved: &DeviceBase,
    saved_model: &str,
    found: &FoundPanel,
) -> Option<u8> {
    let same = saved.device_id == found.device_id;
    let same_case = saved.device_id.eq_ignore_ascii_case(&found.device_id);
    let model = saved_model == found.model;
    let same_location = saved.device_location == found.location;
    match family {
        PanelFamily::Beada => {
            let serial = !found.serial.is_empty() && saved.device_id.ends_with(&found.serial);
            serial
                .then_some(0)
                .or_else(|| by_place(family, saved, model, found))
        }
        PanelFamily::Thermalright | PanelFamily::Thermaltake => {
            by_place(family, saved, model, found)
        }
        PanelFamily::Turing | PanelFamily::LianLi => {
            (!found.device_id.is_empty() && same_case).then_some(1)
        }
        PanelFamily::Jl | PanelFamily::Jonsbo => {
            let exact = (same && model).then_some(if same_location { 1 } else { 2 });
            exact.or_else(|| by_name(saved, model, found))
        }
        PanelFamily::Vmax => {
            let location = saved.device_location.eq_ignore_ascii_case(&found.location)
                || saved.device_location.is_empty();
            let exact = (same_case && location && model).then_some(1);
            exact.or_else(|| by_name(saved, model, found))
        }
    }
}

/// Whether one of the names of a bridge is the saved identifier.
pub(super) fn answers_to(found: &FoundPanel, saved_id: &str) -> bool {
    !saved_id.is_empty()
        && found
            .names
            .iter()
            .any(|name| name.eq_ignore_ascii_case(saved_id))
}

fn by_name(saved: &DeviceBase, model: bool, found: &FoundPanel) -> Option<u8> {
    (model && answers_to(found, &saved.device_id)).then_some(3)
}
