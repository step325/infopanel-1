//! Search of the serial panels (`TuringPanelHelper.cs:61-165`) and choice of
//! the port of a saved one (that of the Linux port, `TuringPanelHelper.cs`).

use std::time::Duration;

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, SerialSettings, Timeout, TransportKind,
};

use super::TuringSerialModel;
use crate::{PanelError, RunContext};

const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);
const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);
const WAKE_PASSES: u32 = 5;
const BETWEEN_PASSES: Duration = Duration::from_millis(1000);

/// The system as the serial driver sees it.
pub struct SerialLinks {
    /// Lists the ports.
    pub enumerator: Box<dyn DeviceEnumerator>,
    /// Opens them.
    pub opener: Box<dyn DeviceOpener>,
}

pub(super) fn is_port_of(device: &DeviceInfo, model: TuringSerialModel) -> bool {
    device.kind == TransportKind::Serial && device.usb_id == Some(model.usb_id())
}

impl SerialLinks {
    fn ports(&mut self) -> Result<Vec<DeviceInfo>, PanelError> {
        let ports = self
            .enumerator
            .devices(TransportKind::Serial, LIST_TIMEOUT)?;
        Ok(ports)
    }

    /// The port of the saved panel: the one with its identifier, else the saved
    /// port while it is still of the model, else the first of the model. Port
    /// names change across replugs.
    pub(super) fn choose(
        &mut self,
        model: TuringSerialModel,
        saved_id: &str,
        saved_port: &str,
    ) -> Result<DeviceInfo, PanelError> {
        let mut ports = self.ports()?;
        ports.retain(|port| is_port_of(port, model));
        let by_id = ports
            .iter()
            .position(|port| port.instance_id.eq_ignore_ascii_case(saved_id));
        let by_path = || ports.iter().position(|port| port.path == saved_port);
        let at = by_id.or_else(by_path).unwrap_or(0);
        ports.into_iter().nth(at).ok_or(PanelError::NotFound)
    }

    /// Opens and closes every port of the 3.5" identifiers, which wakes a
    /// sleeping panel; returns how many there were.
    fn wake_pass(&mut self) -> Result<usize, PanelError> {
        let mut ports = self.ports()?;
        ports.retain(|port| is_port_of(port, TuringSerialModel::Turing35));
        let settings = SerialSettings::new(115_200);
        for port in &ports {
            // A port that cannot be opened is only one that stays asleep.
            drop(self.opener.open_serial(port, &settings, OPEN_TIMEOUT));
        }
        Ok(ports.len())
    }

    /// The count includes the ports already awake, as in the C#: with a 3.5"
    /// connected all the passes are made.
    fn wake(&mut self, context: RunContext<'_>) -> Result<(), PanelError> {
        for pass in 1..=WAKE_PASSES {
            if self.wake_pass()? == 0 || pass == WAKE_PASSES {
                break;
            }
            if !context.wait(BETWEEN_PASSES) {
                return Err(PanelError::Stopped);
            }
        }
        Ok(())
    }
}

/// Wakes the sleeping panels and lists every serial panel with its model, for
/// the list shown to the user.
pub fn discover(
    links: &mut SerialLinks,
    context: RunContext<'_>,
) -> Result<Vec<(DeviceInfo, TuringSerialModel)>, PanelError> {
    links.wake(context)?;
    let ports = links.ports()?.into_iter();
    let panels = ports.filter_map(|port| {
        let model = TuringSerialModel::from_usb_id(port.usb_id?)?;
        Some((port, model))
    });
    Ok(panels.collect())
}
