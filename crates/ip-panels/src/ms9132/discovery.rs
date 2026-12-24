//! The connected bridges, their two interfaces and which panel each drives.

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, Timeout, TransportError, TransportKind,
};

use super::control::Control;
use super::edid::family;
use super::{EdidFamily, MS9132_USB_ID, Ms9132Kind, probe};
use crate::claims::Claims;
use crate::{PanelError, RunContext};

const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);
pub(super) const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);

/// The system as the MS9132 drivers see it.
pub struct Ms9132Links {
    /// Lists the interfaces.
    pub enumerator: Box<dyn DeviceEnumerator>,
    /// Opens them.
    pub opener: Box<dyn DeviceOpener>,
    /// Shared by the drivers of both panels, so that two never take one.
    pub claims: Claims,
}

/// One bridge: its video interface and the HID interfaces that go with it.
pub(super) struct Candidate {
    pub device_id: String,
    pub bulk: DeviceInfo,
    pub hids: Vec<DeviceInfo>,
}

/// The `DeviceId` the C# builds from the serial number.
fn device_id(bulk: &DeviceInfo) -> String {
    match &bulk.serial_number {
        Some(serial) => format!(r"USB\VID_345F&PID_9132\{serial}"),
        None => bulk.instance_id.clone(),
    }
}

impl Candidate {
    pub fn is(&self, saved: &str) -> bool {
        self.device_id.eq_ignore_ascii_case(saved)
            || self.bulk.instance_id.eq_ignore_ascii_case(saved)
    }
}

impl Ms9132Links {
    fn listed(&mut self, kind: TransportKind) -> Result<Vec<DeviceInfo>, TransportError> {
        let mut found = self.enumerator.devices(kind, LIST_TIMEOUT)?;
        found.retain(|info| info.usb_id == Some(MS9132_USB_ID));
        Ok(found)
    }

    /// The HID interfaces of a bridge are those with its serial number, or all
    /// of them when there is only one bridge: never those of another one.
    pub(super) fn candidates(&mut self) -> Result<Vec<Candidate>, TransportError> {
        let bulks = self.listed(TransportKind::Bulk)?;
        let hids = self.listed(TransportKind::Hid)?;
        let alone = bulks.len() == 1;
        let found = bulks.into_iter().map(|bulk| {
            let same = |hid: &&DeviceInfo| {
                bulk.serial_number.is_some() && hid.serial_number == bulk.serial_number
            };
            let mut own: Vec<DeviceInfo> = hids.iter().filter(same).cloned().collect();
            if own.is_empty() && alone {
                own.clone_from(&hids);
            }
            let device_id = device_id(&bulk);
            Candidate {
                device_id,
                bulk,
                hids: own,
            }
        });
        Ok(found.collect())
    }

    /// Opens the first HID interface that answers the probe.
    pub(super) fn control(
        &mut self,
        candidate: &Candidate,
        context: RunContext<'_>,
    ) -> Result<(Control, Option<(u32, u32)>), PanelError> {
        let mut failed = PanelError::NotFound;
        for info in &candidate.hids {
            if context.stop.is_stopped() {
                return Err(PanelError::Stopped);
            }
            let opened = self.opener.open_hid(info, OPEN_TIMEOUT).and_then(|hid| {
                let mut control = Control { hid };
                let size = probe::size(&mut control, context.clock)?;
                Ok((control, size))
            });
            match opened {
                Ok(opened) => return Ok(opened),
                Err(error) => failed = error.into(),
            }
        }
        Err(failed)
    }
}

/// One bridge as the list for the user shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ms9132Found {
    /// What to save as `DeviceId`.
    pub device_id: String,
    /// Physical position.
    pub location: Option<String>,
    /// The panel its EDID names; none if it cannot be read or is that of a
    /// panel not driven here.
    pub kind: Option<Ms9132Kind>,
}

fn kind_of(size: Option<(u32, u32)>) -> Option<Ms9132Kind> {
    match family(size?) {
        EdidFamily::Ds339 => Some(Ms9132Kind::Ds339),
        EdidFamily::Vmax => Some(Ms9132Kind::Vmax46),
        EdidFamily::ValkyrieV360 => None,
    }
}

/// Lists the bridges not held by a running driver, each with the panel its EDID
/// names. Nothing is programmed.
pub fn discover(
    links: &mut Ms9132Links,
    context: RunContext<'_>,
) -> Result<Vec<Ms9132Found>, PanelError> {
    let mut found = Vec::new();
    for candidate in links.candidates()? {
        let Some(_claim) = links.claims.hold(&candidate.device_id) else {
            continue;
        };
        let size = match links.control(&candidate, context) {
            Ok((_, size)) => size,
            Err(PanelError::Stopped) => return Err(PanelError::Stopped),
            Err(_) => None,
        };
        found.push(Ms9132Found {
            device_id: candidate.device_id,
            location: candidate.bulk.location,
            kind: kind_of(size),
        });
    }
    Ok(found)
}
