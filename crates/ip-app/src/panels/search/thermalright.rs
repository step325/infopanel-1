//! The Thermalright panels, and the wrong drivers of those Windows cannot drive
//! (`ThermalrightPanelHelper.cs:60-125`, UI-76).

use ip_panels::thermalright::{self, ThermalrightModel};
use ip_transport::{DeviceInfo, TransportKind};
use ip_ui::FoundPanel;

use super::{Found, Search, found, text};

fn entry(device: &DeviceInfo, model: Option<&ThermalrightModel>) -> FoundPanel {
    let (device_id, location) = thermalright::saved_names(device);
    let model = model.map_or("Unknown", |model| model.enum_name);
    found(&device_id, &location, model)
}

fn same(one: &DeviceInfo, other: &DeviceInfo) -> bool {
    one.kind == TransportKind::Bulk && one.instance_id == other.instance_id
}

impl Search {
    pub(super) fn thermalright(&self) -> Result<Found, String> {
        let mut links = self.links.thermalright();
        let connected = thermalright::discover(&mut links).map_err(text)?;
        let misdriven = match self.links.hardware.judges_drivers() {
            true => thermalright::misdriven(&mut links).map_err(text)?,
            false => Vec::new(),
        };
        let mut all = Found::default();
        for (device, model) in &connected {
            let wrong = misdriven.iter().find(|(other, _)| same(device, other));
            let mut panel = match wrong {
                // Not probed, so its model is not known.
                Some(_) => entry(device, None),
                None => entry(device, *model),
            };
            panel.driver_issue = wrong.map(|(_, driver)| driver.clone());
            all.panels.push(panel);
        }
        let listed = |device: &DeviceInfo| connected.iter().any(|(one, _)| same(one, device));
        let unreached = misdriven.iter().filter(|(device, _)| !listed(device));
        all.warnings
            .extend(unreached.map(|(_, driver)| driver.clone()));
        Ok(all)
    }
}
