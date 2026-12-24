//! The "Discover Devices" button of each family (`Update*PanelDeviceList` of
//! `UsbPanelsPage.xaml.cs` and the `*PanelHelper.cs`), away from the interface.

mod bridges;
#[cfg(test)]
mod tests;
mod thermalright;

use std::sync::Arc;

use ip_panels::jpeg_serial::{self, JpegSerialModel};
use ip_panels::{RunContext, beada, lianli, thermaltake, turing_serial, turing_usb};
use ip_transport::StopSignal;
use ip_ui::{FoundPanel, PanelFamily};

use super::links::Links;

/// What a search gives.
#[derive(Debug, Default)]
pub(crate) struct Found {
    pub(crate) panels: Vec<FoundPanel>,
    /// Wrong drivers of devices that no program reaches, only to be told.
    pub(crate) warnings: Vec<String>,
}

impl From<Vec<FoundPanel>> for Found {
    fn from(panels: Vec<FoundPanel>) -> Self {
        Self {
            panels,
            warnings: Vec::new(),
        }
    }
}

/// A search that can run on its own thread.
pub(crate) struct Search {
    links: Arc<Links>,
    /// Raised when the program ends.
    stop: StopSignal,
}

fn found(device_id: &str, location: &str, model: &str) -> FoundPanel {
    FoundPanel {
        device_id: device_id.to_owned(),
        location: location.to_owned(),
        model: model.to_owned(),
        ..FoundPanel::default()
    }
}

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

impl Search {
    pub(super) fn new(links: Arc<Links>, stop: StopSignal) -> Self {
        Self { links, stop }
    }

    fn context(&self) -> RunContext<'_> {
        RunContext::new(&self.links.clock, &self.stop)
    }

    fn beada(&self) -> Result<Vec<FoundPanel>, String> {
        let mut links = self.links.beada();
        let panels = beada::discover(&mut links, self.context()).map_err(text)?;
        let named = panels.into_iter().filter_map(|(device, info)| {
            let location = device.location.unwrap_or_default();
            let id = device.instance_id;
            (!id.is_empty() && !location.is_empty()).then(|| FoundPanel {
                serial: info.serial_number,
                ..found(&id, &location, info.model.enum_name)
            })
        });
        Ok(named.collect())
    }

    fn turing(&self) -> Result<Vec<FoundPanel>, String> {
        let mut enumerator = self.links.hardware.enumerator();
        let usb = turing_usb::discover(enumerator.as_mut()).map_err(text)?;
        let mut panels: Vec<FoundPanel> = usb
            .into_iter()
            .map(|(device, model)| {
                let location = device.location.unwrap_or_default();
                found(&device.instance_id, &location, model.enum_name)
            })
            .collect();
        let mut links = self.links.serial();
        let serial = turing_serial::discover(&mut links, self.context()).map_err(text)?;
        panels.extend(
            serial
                .into_iter()
                .map(|(device, model)| found(&device.instance_id, &device.path, model.enum_name())),
        );
        Ok(panels)
    }

    fn lian_li(&self) -> Result<Vec<FoundPanel>, String> {
        let mut enumerator = self.links.hardware.enumerator();
        let panels = lianli::discover(enumerator.as_mut()).map_err(text)?;
        let placed = panels.into_iter().filter_map(|(device, model)| {
            let location = device.location.filter(|place| !place.is_empty())?;
            Some(found(&device.instance_id, &location, model.enum_name))
        });
        Ok(placed.collect())
    }

    fn thermaltake(&self) -> Result<Vec<FoundPanel>, String> {
        let mut links = self.links.thermaltake();
        let panels = thermaltake::discover(&mut links).map_err(text)?;
        let panels = panels
            .into_iter()
            .map(|panel| found(&panel.device_id, &panel.location, panel.model.enum_name));
        Ok(panels.collect())
    }

    /// The Chill Arcs on the serial ports.
    fn jl(&self) -> Result<Vec<FoundPanel>, String> {
        let mut links = self.links.jpeg();
        let panels = jpeg_serial::discover(&mut links, true).map_err(text)?;
        let jl = panels
            .into_iter()
            .filter(|(_, model)| *model == JpegSerialModel::ChillArc360);
        Ok(jl
            .map(|(device, model)| FoundPanel {
                frame_rate: Some(30),
                ..found(&device.instance_id, &device.path, model.enum_name())
            })
            .collect())
    }

    /// What is connected of `family`.
    pub(crate) fn run(&self, family: PanelFamily) -> Result<Found, String> {
        let panels = match family {
            PanelFamily::Beada => self.beada()?,
            PanelFamily::Turing => self.turing()?,
            PanelFamily::LianLi => self.lian_li()?,
            PanelFamily::Thermalright => return self.thermalright(),
            PanelFamily::Thermaltake => self.thermaltake()?,
            PanelFamily::Jl => self.jl()?,
            PanelFamily::Jonsbo => self.jonsbo()?,
            PanelFamily::Vmax => self.vmax()?,
        };
        Ok(panels.into())
    }
}
