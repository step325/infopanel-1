//! The connected bridges and which panel each drives.

use ip_transport::{
    DeviceEnumerator, DeviceInfo, DeviceOpener, Timeout, TransportError, TransportKind,
};

use super::bridges::{Bridges, group};
use super::candidate::{Candidate, is_one_of};
use super::control::Control;
use super::edid::family;
use super::probe::{self, Probe};
use super::{EdidFamily, MS9132_USB_ID, Ms9132Kind};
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

impl Ms9132Links {
    fn listed(&mut self, kind: TransportKind) -> Result<Vec<DeviceInfo>, TransportError> {
        let mut found = self.enumerator.devices(kind, LIST_TIMEOUT)?;
        found.retain(|info| info.usb_id == Some(MS9132_USB_ID));
        Ok(found)
    }

    /// The connected bridges, with their interfaces.
    pub(super) fn bridges(&mut self) -> Result<Bridges, TransportError> {
        let bulks = self.listed(TransportKind::Bulk)?;
        let hids = self.listed(TransportKind::Hid)?;
        Ok(group(bulks, hids))
    }

    /// Opens the first HID interface that answers the probe, or else the first
    /// that takes its reports, the size then unknown: the panel may answer only
    /// once powered on.
    pub(super) fn control(
        &mut self,
        candidate: &Candidate,
        context: RunContext<'_>,
    ) -> Result<(Control, Option<(u32, u32)>), PanelError> {
        let mut failed = PanelError::NotFound;
        let mut silent = None;
        for info in &candidate.hids {
            if context.stop.is_stopped() {
                return Err(PanelError::Stopped);
            }
            let opened = self.opener.open_hid(info, OPEN_TIMEOUT).and_then(|hid| {
                let mut control = Control { hid };
                let probed = probe::size(&mut control, context.clock)?;
                Ok((control, probed))
            });
            match opened {
                Ok((control, Probe::Read(size))) => return Ok((control, size)),
                Ok((control, Probe::Silent)) => {
                    silent.get_or_insert(control);
                }
                Err(error) => failed = error.into(),
            }
        }
        silent.map(|control| (control, None)).ok_or(failed)
    }
}

/// One bridge as the list for the user shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ms9132Found {
    /// What to save as `DeviceId`. To compare it with saved panels use
    /// [`Ms9132Found::is`].
    pub device_id: String,
    /// Every name the bridge may have been saved by.
    names: Vec<String>,
    /// Width and height the EDID says, if it was read.
    pub size: Option<(u32, u32)>,
    /// Physical position.
    pub location: Option<String>,
    /// The panel its EDID names, the DS339 for a size of no other one or an
    /// EDID not read; none for a panel not driven here.
    pub kind: Option<Ms9132Kind>,
}

impl Ms9132Found {
    /// Every name the bridge may have been saved by, for a list that compares
    /// them after the search (the rule of [`Ms9132Found::is`]).
    #[must_use]
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// Whether the panel saved as `saved` is this bridge. Use this and not the
    /// equality with `device_id`: without serial numbers the name changes when
    /// the video driver is installed. A name that is the identifier of an
    /// interface of one listed bridge is of that bridge alone. Other names may
    /// be of several: with a shared name imported, such as that of two twins
    /// without serial number, this is true of each. A page listing the panels
    /// must then show them all and let the user choose, not hide them as already
    /// saved.
    #[must_use]
    pub fn is(&self, saved: &str) -> bool {
        is_one_of(&self.names, saved)
    }
}

/// The families of the choice of the bridge: the Jonsbo one is sold behind
/// panels of several sizes (`JonsboPanelDeviceTask.cs:320-343`).
fn kind_of(size: Option<(u32, u32)>) -> Option<Ms9132Kind> {
    match size {
        Some((320, 960)) => Some(Ms9132Kind::Vmax46),
        Some(size) if family(size) == EdidFamily::ValkyrieV360 => None,
        _ => Some(Ms9132Kind::Ds339),
    }
}

/// The name to save `candidate` by: that of an interface if another bridge
/// bears the same one, so that the two can be chosen apart.
fn proposed(candidate: &Candidate, list: &[Candidate]) -> String {
    let name = &candidate.device_id;
    let shared = list.iter().filter(|other| other.is(name)).count() > 1;
    match candidate.instance_id().filter(|_| shared) {
        Some(id) => id.to_owned(),
        None => name.clone(),
    }
}

/// Every name `candidate` may have been saved by, but those that are the
/// identifier of an interface of another bridge and of none of its own.
fn own_names(candidate: &Candidate, list: &[Candidate]) -> Vec<String> {
    let mut names = candidate.ids();
    names.retain(|name| {
        candidate.has_interface(name) || !list.iter().any(|other| other.has_interface(name))
    });
    names
}

/// Lists the bridges not held by a running driver, each with the panel its EDID
/// names, those of which only the HID interface is seen included
/// (`JonsboPanelHelper.cs:67-91`). Nothing is programmed.
pub fn discover(
    links: &mut Ms9132Links,
    context: RunContext<'_>,
) -> Result<Vec<Ms9132Found>, PanelError> {
    let mut found = Vec::new();
    let list = links.bridges()?.list;
    for candidate in &list {
        let Some(_claims) = candidate.hold(&links.claims) else {
            continue;
        };
        let size = match links.control(candidate, context) {
            Ok((_, size)) => size,
            Err(PanelError::Stopped) => return Err(PanelError::Stopped),
            Err(_) => None,
        };
        found.push(Ms9132Found {
            location: candidate.location(),
            size,
            names: own_names(candidate, &list),
            device_id: proposed(candidate, &list),
            kind: kind_of(size),
        });
    }
    Ok(found)
}
