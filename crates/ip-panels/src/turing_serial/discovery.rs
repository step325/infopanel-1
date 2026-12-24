//! Search of the serial panels (`TuringPanelHelper.cs:61-165`) and choice of
//! the port of a saved one. Looking for it again at every opening and waking the
//! sleeping 5" are those of the Linux port (`TuringPanelHelper.cs`).

use std::time::Duration;

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, SerialSettings, Timeout, TransportKind, UsbId,
};

use super::TuringSerialModel;
use crate::{PanelError, RunContext};

const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);
const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);
const WAKE_PASSES: u32 = 5;
const BETWEEN_PASSES: Duration = Duration::from_millis(1000);
/// CT21INCH: the port a sleeping 5" shows instead of its own.
const ASLEEP_5_INCH: UsbId = UsbId::new(0x1a86, 0xca21);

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

fn is_asleep_5_inch(device: &DeviceInfo) -> bool {
    device.kind == TransportKind::Serial && device.usb_id == Some(ASLEEP_5_INCH)
}

/// The ports that keep a panel asleep until they are opened.
fn sleeps(device: &DeviceInfo) -> bool {
    is_port_of(device, TuringSerialModel::Turing35) || is_asleep_5_inch(device)
}

/// Whether an identifier names one panel, by the instance part of a
/// `PNPDeviceID`. The Linux port saves vendor and product only.
fn names_a_panel(id: &str) -> bool {
    id.split('\\')
        .nth(2)
        .is_some_and(|instance| !instance.is_empty())
}

/// The port of the saved panel among those of its model: the one with its
/// identifier, else the saved port as the C# takes it, else the first that is
/// not known to be another panel's. Port names change across replugs.
fn pick(ports: &[DeviceInfo], saved_id: &str, saved_port: &str) -> Option<usize> {
    let ours = |port: &DeviceInfo| port.instance_id.eq_ignore_ascii_case(saved_id);
    let saved = |port: &DeviceInfo| port.path == saved_port;
    let another = |port: &DeviceInfo| {
        !ours(port) && names_a_panel(saved_id) && names_a_panel(&port.instance_id)
    };
    ports
        .iter()
        .position(|port| ours(port) && saved(port))
        .or_else(|| ports.iter().position(ours))
        .or_else(|| ports.iter().position(saved))
        .or_else(|| ports.iter().position(|port| !another(port)))
}

impl SerialLinks {
    fn ports(&mut self) -> Result<Vec<DeviceInfo>, PanelError> {
        let ports = self
            .enumerator
            .devices(TransportKind::Serial, LIST_TIMEOUT)?;
        Ok(ports)
    }

    fn choose(
        &mut self,
        model: TuringSerialModel,
        saved_id: &str,
        saved_port: &str,
    ) -> Result<DeviceInfo, PanelError> {
        let mut ports = self.ports()?;
        ports.retain(|port| is_port_of(port, model));
        let at = pick(&ports, saved_id, saved_port).ok_or(PanelError::NotFound)?;
        Ok(ports.swap_remove(at))
    }

    /// The port to open for the saved panel. A 5" that is not there is woken
    /// first; the other ports, which may be in use, are left alone.
    pub(super) fn resolve(
        &mut self,
        model: TuringSerialModel,
        saved_id: &str,
        saved_port: &str,
        context: RunContext<'_>,
    ) -> Result<DeviceInfo, PanelError> {
        match self.choose(model, saved_id, saved_port) {
            Err(PanelError::NotFound) if model == TuringSerialModel::Rev5Inch => {
                self.wake(context, is_asleep_5_inch)?;
                self.choose(model, saved_id, saved_port)
            }
            chosen => chosen,
        }
    }

    /// Opens and closes every `wanted` port, which wakes its panel
    /// (`GetPortsToWake`); returns how many there were.
    fn wake_pass(&mut self, wanted: fn(&DeviceInfo) -> bool) -> Result<usize, PanelError> {
        let mut ports = self.ports()?;
        // Some 5" keep the sleeping port beside the awake one.
        let awake = ports.iter().any(|port| {
            is_port_of(port, TuringSerialModel::Rev5Inch)
                || is_port_of(port, TuringSerialModel::Rev2Inch)
        });
        ports.retain(|port| wanted(port) && !(awake && is_asleep_5_inch(port)));
        for port in &ports {
            let mut settings = SerialSettings::new(115_200);
            if is_asleep_5_inch(port) {
                settings = settings.with_rts_cts();
            }
            // A port that cannot be opened is only one that stays asleep.
            drop(self.opener.open_serial(port, &settings, OPEN_TIMEOUT));
        }
        Ok(ports.len())
    }

    /// The count includes the ports already awake, as in the C#: with a 3.5"
    /// connected all the passes are made.
    fn wake(
        &mut self,
        context: RunContext<'_>,
        wanted: fn(&DeviceInfo) -> bool,
    ) -> Result<(), PanelError> {
        for pass in 1..=WAKE_PASSES {
            if self.wake_pass(wanted)? == 0 || pass == WAKE_PASSES {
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
    links.wake(context, sleeps)?;
    let ports = links.ports()?.into_iter();
    let panels = ports.filter_map(|port| {
        let model = TuringSerialModel::from_usb_id(port.usb_id?)?;
        Some((port, model))
    });
    Ok(panels.collect())
}
