//! The serial ports of these panels and the choice of the saved one.

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, Timeout, TransportError, TransportKind,
};

use super::{JpegSerialModel, is_port_of};
use crate::PanelError;

const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);

/// The system as the serial JPEG drivers see it.
pub struct JpegSerialLinks {
    /// Lists the ports.
    pub enumerator: Box<dyn DeviceEnumerator>,
    /// Opens them.
    pub opener: Box<dyn DeviceOpener>,
}

impl JpegSerialLinks {
    fn ports(&mut self) -> Result<Vec<DeviceInfo>, TransportError> {
        self.enumerator.devices(TransportKind::Serial, LIST_TIMEOUT)
    }

    /// The port with the saved identifier, wherever it now is; else the saved
    /// port, if a panel of the model is on it. The C# opens the saved port
    /// whatever it holds.
    pub(super) fn resolve(
        &mut self,
        model: JpegSerialModel,
        oem_pids: bool,
        saved_id: &str,
        saved_port: &str,
    ) -> Result<DeviceInfo, PanelError> {
        let mut ports = self.ports()?;
        ports.retain(|port| is_port_of(port, model, oem_pids));
        let ours = |port: &DeviceInfo| port.instance_id.eq_ignore_ascii_case(saved_id);
        let saved = |port: &DeviceInfo| port.path.eq_ignore_ascii_case(saved_port);
        let at = ports
            .iter()
            .position(|port| ours(port) && saved(port))
            .or_else(|| ports.iter().position(ours))
            .or_else(|| ports.iter().position(saved))
            .ok_or(PanelError::NotFound)?;
        Ok(ports.swap_remove(at))
    }
}

/// Every port of these panels with its model, for the list shown to the user.
/// A JL is always the Chill Arc, as in the C#.
pub fn discover(
    links: &mut JpegSerialLinks,
    oem_pids: bool,
) -> Result<Vec<(DeviceInfo, JpegSerialModel)>, PanelError> {
    let ports = links.ports()?.into_iter();
    let panels = ports.filter_map(|port| {
        let found = [JpegSerialModel::Ds916, JpegSerialModel::ChillArc360]
            .into_iter()
            .find(|&model| is_port_of(&port, model, oem_pids))?;
        Some((port, found))
    });
    Ok(panels.collect())
}
