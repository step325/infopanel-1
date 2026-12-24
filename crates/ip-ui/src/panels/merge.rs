//! What a search adds to the saved panels of a family (`UsbPanelsPage.xaml.cs`). Unlike
//! the original, one scan gives a saved entry to one panel only, so that a second panel
//! like the first is added; and a name several bridges answer to is left to the user.

use ip_model::{Guid, Listed, PanelDevice};

use super::family::Family;
use super::matching::{answers_to, rank};
use crate::state::PanelChoice;
use crate::{FoundPanel, PanelFamily};

/// The saved entries several bridges answer to; those bridges are taken out of `found`.
/// A bridge another entry names by itself is that entry's.
fn ambiguous<M: Family>(
    devices: &[Listed<PanelDevice<M>>],
    found: &mut Vec<FoundPanel>,
) -> Vec<PanelChoice> {
    let mut choices = Vec::new();
    let known = || devices.iter().filter_map(Listed::known);
    let named = |id: &str| known().any(|device| device.base.device_id == id);
    for device in known() {
        let saved = &device.base.device_id;
        // A name that is the identifier of one of them is that one.
        if found.iter().any(|panel| panel.device_id == *saved) {
            continue;
        }
        let (candidates, others): (Vec<_>, Vec<_>) = std::mem::take(found)
            .into_iter()
            .partition(|panel| answers_to(panel, saved) && !named(&panel.device_id));
        *found = others;
        if candidates.len() < 2 {
            found.extend(candidates);
            continue;
        }
        choices.push(PanelChoice {
            family: M::FAMILY,
            saved_id: saved.clone(),
            saved_location: device.base.device_location.clone(),
            candidates,
        });
    }
    choices
}

/// Gives each saved panel its found one, the strongest rules first; returns the found
/// panels nobody claims.
fn claim<M: Family>(
    devices: &mut [Listed<PanelDevice<M>>],
    found: Vec<FoundPanel>,
) -> Vec<FoundPanel> {
    let mut pairs = Vec::new();
    for (at, device) in devices.iter().enumerate() {
        let Some(device) = device.known() else {
            continue;
        };
        let model = device.model.name();
        for (which, panel) in found.iter().enumerate() {
            if let Some(rank) = rank(M::FAMILY, &device.base, model, panel) {
                pairs.push((rank, at, which));
            }
        }
    }
    pairs.sort_unstable();
    let mut claimed = vec![None; found.len()];
    let mut taken = vec![false; devices.len()];
    for (_, at, which) in pairs {
        if !taken[at] && claimed[which].is_none() {
            (taken[at], claimed[which]) = (true, Some(at));
        }
    }
    let mut new = Vec::new();
    for (panel, at) in found.into_iter().zip(claimed) {
        match at.and_then(|at| devices.get_mut(at)) {
            Some(Listed::Known(device)) => refresh(device, &panel),
            _ => new.push(panel),
        }
    }
    new
}

/// The place may have changed; a Lian Li panel takes the model found too.
fn refresh<M: Family>(device: &mut PanelDevice<M>, panel: &FoundPanel) {
    device.base.device_location.clone_from(&panel.location);
    if M::FAMILY == PanelFamily::LianLi {
        device.model = M::parse(&panel.model);
    }
}

fn added<M: Family>(panel: FoundPanel, profile: Guid) -> PanelDevice<M> {
    let mut device = M::new_device();
    device.model = M::parse(&panel.model);
    device.base.device_id = panel.device_id;
    device.base.device_location = panel.location;
    device.base.profile_guid = profile;
    let start = match M::FAMILY {
        PanelFamily::Jl => Some(panel.frame_rate.unwrap_or(30)),
        PanelFamily::Jonsbo => Some(panel.frame_rate.unwrap_or(25)),
        _ => None,
    };
    if let (Some(rate), Some(stream)) = (start, M::extras(&mut device.options).stream) {
        stream.target_frame_rate = rate;
    }
    device
}

/// Merges a scan into the saved panels; returns what the user has to choose.
pub(crate) fn merge<M: Family>(
    devices: &mut Vec<Listed<PanelDevice<M>>>,
    mut found: Vec<FoundPanel>,
    profile: Guid,
) -> Vec<PanelChoice> {
    let mut seen: Vec<(String, String)> = Vec::new();
    found.retain(|panel| {
        let at = (panel.device_id.clone(), panel.location.clone());
        let twice = seen.contains(&at);
        seen.push(at);
        !twice
    });
    let choices = ambiguous(devices, &mut found);
    for panel in claim(devices, found) {
        devices.push(Listed::Known(added(panel, profile)));
    }
    choices
}
