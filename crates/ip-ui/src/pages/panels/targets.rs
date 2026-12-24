//! The panels a hotkey can act on: those saved, of all eight families (the list of the
//! original has four).

use super::FAMILIES;
use crate::PanelFamily;
use crate::hotkeys::device_type;
use crate::pages::Screen;
use crate::panels::family::{Family, with_family};
use crate::panels::rules::is_lian_li;

/// One saved panel, as a hotkey names it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Target {
    pub device_type: &'static str,
    pub device_id: String,
    /// As a binding saves it: the original keeps none for Turzx and Lian Li.
    pub location: String,
    pub label: String,
}

fn collect<M: Family>(screen: &mut Screen<'_>, targets: &mut Vec<Target>) {
    let devices = M::devices(&mut screen.state.settings.devices);
    for device in devices.iter().filter_map(ip_model::Listed::known) {
        let id = &device.base.device_id;
        if M::FAMILY == PanelFamily::Turing && is_lian_li(id) {
            continue;
        }
        let model = device.model.name();
        let info = screen.backend.panel_model(M::FAMILY, id, model);
        let name = info.map_or_else(|| model.to_owned(), |info| info.name);
        let label = match M::FAMILY {
            PanelFamily::Beada => format!("BeadaPanel {name}"),
            _ => name,
        };
        let location = match M::FAMILY {
            PanelFamily::Turing | PanelFamily::LianLi => String::new(),
            _ => device.base.device_location.clone(),
        };
        targets.push(Target {
            device_type: device_type(M::FAMILY),
            device_id: id.clone(),
            location,
            label,
        });
    }
}

/// The list, where two panels of one name are told apart by identifier and place.
pub(super) fn targets(screen: &mut Screen<'_>) -> Vec<Target> {
    let mut targets = Vec::new();
    for family in FAMILIES {
        with_family!(family, M => collect::<M>(screen, &mut targets));
    }
    let names: Vec<String> = targets.iter().map(|t| t.label.clone()).collect();
    for target in &mut targets {
        if names.iter().filter(|name| **name == target.label).count() > 1 {
            let apart = format!(" ({} {})", target.device_id, target.location);
            target.label.push_str(&apart);
        }
    }
    targets
}

/// The panel a binding is about, preferably at its place.
pub(super) fn find<'a>(
    targets: &'a [Target],
    device_type: &str,
    id: &str,
    location: &str,
) -> Option<&'a Target> {
    let of = |t: &&Target| t.device_type == device_type && t.device_id == id;
    let there = targets.iter().filter(of).find(|t| t.location == location);
    there.or_else(|| targets.iter().find(of))
}
