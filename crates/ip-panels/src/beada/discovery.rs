//! Search of the connected panels (`UsbPanelsPage.xaml.cs:58`,
//! `BeadaPanelHelper.cs`).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ip_transport::{
    Clock, DeviceEnumerator, DeviceInfo, DeviceOpener, Timeout, TransportError, TransportKind,
};

use super::query::query;
use super::{BeadaPanelInfo, USB_ID};
use crate::{PanelError, RunContext};

const LIST_TIMEOUT: Timeout = Timeout::from_millis(2000);
const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);
const QUERY_TIMEOUT: Timeout = Timeout::from_millis(1000);
const KEPT_FOR: Duration = Duration::from_secs(2);

type Answers = HashMap<String, (Duration, BeadaPanelInfo)>;

/// The answers of the last two seconds, by device path. Clones share it, and
/// only one panel at a time is asked through it, as in the C#.
#[derive(Debug, Clone, Default)]
pub struct ProbeCache(Arc<Mutex<Answers>>);

impl ProbeCache {
    /// Who the device is; none if it cannot be opened or does not answer, as a
    /// panel already in use does not.
    fn panel_info(
        &self,
        device: &DeviceInfo,
        opener: &mut dyn DeviceOpener,
        clock: &dyn Clock,
    ) -> Option<BeadaPanelInfo> {
        let mut answers = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((until, info)) = answers.get(&device.path)
            && clock.now() < *until
        {
            return Some(info.clone());
        }
        let mut bulk = opener.open_bulk(device, 0, OPEN_TIMEOUT).ok()?;
        let info = query(bulk.as_mut(), QUERY_TIMEOUT).ok().flatten()?;
        let until = clock.now().saturating_add(KEPT_FOR);
        answers.insert(device.path.clone(), (until, info.clone()));
        Some(info)
    }
}

/// The system as the Beada driver sees it.
pub struct BeadaLinks {
    /// Lists the devices.
    pub enumerator: Box<dyn DeviceEnumerator>,
    /// Opens them.
    pub opener: Box<dyn DeviceOpener>,
    /// Shared by every Beada driver and search.
    pub probes: ProbeCache,
}

/// Whether a listed device carries the identifiers of a BeadaPanel.
pub(super) fn is_beada(device: &DeviceInfo) -> bool {
    device.kind == TransportKind::Bulk && device.usb_id == Some(USB_ID)
}

impl BeadaLinks {
    fn listed(&mut self) -> Result<Vec<DeviceInfo>, TransportError> {
        let mut devices = self.enumerator.devices(TransportKind::Bulk, LIST_TIMEOUT)?;
        devices.retain(is_beada);
        Ok(devices)
    }

    /// Asks the devices one after the other until `wanted` accepts an answer.
    pub(super) fn find(
        &mut self,
        context: RunContext<'_>,
        mut wanted: impl FnMut(&DeviceInfo, BeadaPanelInfo) -> bool,
    ) -> Result<Option<DeviceInfo>, PanelError> {
        for device in self.listed()? {
            if context.stop.is_stopped() {
                return Err(PanelError::Stopped);
            }
            let opener = self.opener.as_mut();
            let info = self.probes.panel_info(&device, opener, context.clock);
            if info.is_some_and(|info| wanted(&device, info)) {
                return Ok(Some(device));
            }
        }
        Ok(None)
    }
}

/// Every panel that answers, for the list shown to the user.
pub fn discover(
    links: &mut BeadaLinks,
    context: RunContext<'_>,
) -> Result<Vec<(DeviceInfo, BeadaPanelInfo)>, PanelError> {
    let mut found = Vec::new();
    links.find(context, |device, info| {
        found.push((device.clone(), info));
        false
    })?;
    Ok(found)
}
