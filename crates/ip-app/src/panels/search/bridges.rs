//! The panels behind an MS9132 bridge, and the Jonsbo DS916 of a serial port.

#[cfg(test)]
mod tests;

use ip_panels::jpeg_serial::{self, JpegSerialModel};
use ip_panels::ms9132::{self, Ms9132Found, Ms9132Kind};
use ip_ui::FoundPanel;

use super::{Search, found, text};

/// How the C# names a DS339: the serial number of its identifier.
const BRIDGE: &str = r"USB\VID_345F&PID_9132\";

/// The serial number of a bridge identifier, or `MS9132` (`JonsboPanelHelper.cs:77-85`).
fn serial_of(device_id: &str) -> &str {
    let after = device_id.get(BRIDGE.len()..);
    let named = device_id
        .get(..BRIDGE.len())
        .is_some_and(|start| start.eq_ignore_ascii_case(BRIDGE));
    after
        .filter(|serial| named && !serial.is_empty() && !serial.contains('\\'))
        .unwrap_or("MS9132")
}

impl Search {
    fn bridges(&self, kind: Ms9132Kind) -> Result<Vec<Ms9132Found>, String> {
        let mut links = self.links.ms9132();
        let found = ms9132::discover(&mut links, self.context()).map_err(text)?;
        let mine = found.into_iter().filter(|panel| panel.kind == Some(kind));
        Ok(mine.collect())
    }

    /// The DS916 on the serial ports.
    pub(super) fn jonsbo_serial(&self) -> Result<Vec<FoundPanel>, String> {
        let mut links = self.links.jpeg();
        let ports = jpeg_serial::discover(&mut links, false).map_err(text)?;
        let serial = ports
            .into_iter()
            .filter(|(_, model)| *model == JpegSerialModel::Ds916);
        let panels = serial.map(|(device, model)| FoundPanel {
            frame_rate: Some(25),
            ..found(&device.instance_id, &device.path, model.enum_name())
        });
        Ok(panels.collect())
    }

    /// The DS339 behind an MS9132 bridge.
    pub(super) fn jonsbo_bridges(&self) -> Result<Vec<FoundPanel>, String> {
        let bridges = self.bridges(Ms9132Kind::Ds339)?;
        let panels = bridges.iter().map(|bridge| FoundPanel {
            names: bridge.names().to_vec(),
            frame_rate: Some(15),
            ..found(&bridge.device_id, serial_of(&bridge.device_id), "DS339")
        });
        Ok(panels.collect())
    }

    pub(super) fn vmax(&self) -> Result<Vec<FoundPanel>, String> {
        let bridges = self.bridges(Ms9132Kind::Vmax46)?;
        let panels = bridges.iter().map(|bridge| {
            let location = bridge.location.as_deref().unwrap_or_default();
            FoundPanel {
                names: bridge.names().to_vec(),
                ..found(&bridge.device_id, location, "Vmax46Inch")
            }
        });
        Ok(panels.collect())
    }
}
