//! The driver of one saved panel.

use std::time::Duration;

use ip_transport::{DeviceInfo, Timeout, TransportKind};

use super::port::Port;
use super::session::{Look, ThermaltakeSession};
use super::{ThermaltakeLinks, ThermaltakeModel, device_id};
use crate::claims::Claim;
use crate::{
    LifecyclePolicy, PanelDriver, PanelError, PanelSession, PanelSettings, RunContext,
    SharedEncoder,
};

const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);

/// What the settings file holds of one panel.
#[derive(Debug, Clone)]
pub struct ThermaltakeConfig {
    /// `DeviceId`, taken from the HID path.
    pub device_id: String,
    /// `Model`.
    pub model: &'static ThermaltakeModel,
}

/// Drives one Thermaltake or ASRock panel.
pub struct ThermaltakeDriver {
    config: ThermaltakeConfig,
    links: ThermaltakeLinks,
    encoder: SharedEncoder,
    /// Keeps the saved panel from being taken by another driver.
    _saved: Claim,
}

impl ThermaltakeDriver {
    /// The driver of the panel saved in `config`.
    #[must_use]
    pub fn new(config: ThermaltakeConfig, links: ThermaltakeLinks, encoder: SharedEncoder) -> Self {
        let saved = links.claims.reserve(&config.device_id);
        Self {
            config,
            links,
            encoder,
            _saved: saved,
        }
    }
}

impl PanelDriver for ThermaltakeDriver {
    fn recognizes(&self, info: &DeviceInfo) -> bool {
        info.kind == TransportKind::Hid
            && info.usb_id == Some(self.config.model.usb)
            && device_id(&info.path).eq_ignore_ascii_case(&self.config.device_id)
    }

    /// A second for the first three failures, then five (`TTD:55-96`), and no
    /// wait at the start. The C# waits two after a refused handshake.
    fn lifecycle_policy(&self) -> LifecyclePolicy {
        LifecyclePolicy {
            start_delay: Duration::ZERO,
            ..LifecyclePolicy::default()
        }
    }

    fn open(
        &mut self,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        if context.stop.is_stopped() {
            return Err(PanelError::Stopped);
        }
        let model = self.config.model;
        let (device, claim) = self.links.panel(model, &self.config.device_id)?;
        let hid = self.links.opener.open_hid(&device, OPEN_TIMEOUT)?;
        let mut port = Port::new(hid);
        if let Err(error) = port.handshake(context) {
            // The C# says goodbye however the handshake ends; its cause counts.
            let _ = port.goodbye(&context.farewell());
            return Err(error);
        }
        let look = Look {
            brightness: settings.brightness.min(100),
            quality: settings.jpeg_quality,
        };
        let encoder = self.encoder.clone();
        Ok(Box::new(ThermaltakeSession::new(
            port, model, encoder, look, claim,
        )))
    }
}
