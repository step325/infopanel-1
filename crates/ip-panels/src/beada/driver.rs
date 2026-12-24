//! The driver of one saved BeadaPanel.

use ip_transport::{DeviceInfo, Timeout};

use super::discovery::is_beada;
use super::session::BeadaSession;
use super::{BeadaLinks, matches_saved};
use crate::{LifecyclePolicy, PanelDriver, PanelError, PanelSession, PanelSettings, RunContext};

const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);

/// Drives the panel saved under one device identifier.
pub struct BeadaDriver {
    saved_id: String,
    links: BeadaLinks,
}

impl BeadaDriver {
    /// `saved_id` is the `DeviceId` of the settings.
    #[must_use]
    pub fn new(saved_id: &str, links: BeadaLinks) -> Self {
        let saved_id = saved_id.to_owned();
        Self { saved_id, links }
    }
}

impl PanelDriver for BeadaDriver {
    fn recognizes(&self, info: &DeviceInfo) -> bool {
        is_beada(info)
    }

    fn lifecycle_policy(&self) -> LifecyclePolicy {
        LifecyclePolicy::supervised()
    }

    fn open(
        &mut self,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        let saved = &self.saved_id;
        let device = self.links.find(context, |device, info| {
            matches_saved(saved, &device.instance_id, &info.serial_number)
        })?;
        let device = device.ok_or(PanelError::NotFound)?;
        // Interface 0: the opener selects configuration 1 only if it must.
        let bulk = self.links.opener.open_bulk(&device, 0, OPEN_TIMEOUT)?;
        let session = BeadaSession::open(bulk, settings.brightness, context)?;
        Ok(Box::new(session))
    }
}
