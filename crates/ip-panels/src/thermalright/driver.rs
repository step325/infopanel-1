//! The driver of one saved panel.

use std::time::Duration;

use ip_transport::{DeviceInfo, Timeout};

use super::channel::Channel;
use super::claims::Claim;
use super::discovery::{chizhu_at, is_trofeo_hid};
use super::picture::{Look, Picture};
use super::session::ThermalrightSession;
use super::upgrade::bulk_of;
use super::{
    Identity, IdentitySlot, MaskOverlays, Protocol, ThermalrightLinks, ThermalrightModel,
    Transport, chizhu_link, trofeo_link,
};
use crate::prepared::Prepared;
use crate::{
    LifecyclePolicy, PanelDriver, PanelError, PanelSession, PanelSettings, RunContext,
    SharedEncoder,
};

const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);
/// Pause between the answer to the init and the first picture.
const SETTLE: Duration = Duration::from_millis(100);

/// What the settings file holds of one panel.
#[derive(Debug, Clone)]
pub struct ThermalrightConfig {
    /// `DeviceId`, which names a ChiZhu panel.
    pub device_id: String,
    /// `DeviceLocation`, the path that names a Trofeo panel.
    pub location: String,
    /// `Model`; none for `Unknown`.
    pub model: Option<&'static ThermalrightModel>,
    /// The overlays of the mask chosen, if any.
    pub mask: Option<MaskOverlays>,
}

#[derive(Clone, Copy)]
enum Family {
    ChiZhu,
    /// With the saved model, which an unknown `PM` leaves in place.
    Trofeo(&'static ThermalrightModel),
}

/// Drives one Thermalright panel.
pub struct ThermalrightDriver {
    config: ThermalrightConfig,
    family: Family,
    links: ThermalrightLinks,
    encoder: SharedEncoder,
    identity: IdentitySlot,
    /// Whether a Trofeo moves to its bulk interface.
    switches: bool,
    /// Keeps the saved path of a Trofeo from being taken by another driver.
    _saved: Option<Claim>,
}

impl ThermalrightDriver {
    /// The driver of the panel saved in `config`; none for the models of the
    /// protocols not ported yet (LY, LY1, ALi, SCSI).
    #[must_use]
    pub fn new(
        config: ThermalrightConfig,
        links: ThermalrightLinks,
        encoder: SharedEncoder,
    ) -> Option<Self> {
        let family = match config.model {
            None => Family::ChiZhu,
            Some(model) => match (model.transport, model.protocol) {
                (Transport::WinUsb, Protocol::ChiZhu) => Family::ChiZhu,
                (Transport::Hid, Protocol::Trofeo) => Family::Trofeo(model),
                _ => return None,
            },
        };
        let saved =
            matches!(family, Family::Trofeo(_)).then(|| links.claims.reserve(&config.location));
        Some(Self {
            config,
            family,
            links,
            encoder,
            identity: IdentitySlot::default(),
            switches: true,
            _saved: saved,
        })
    }

    /// The same driver leaving the pictures of a Trofeo on HID, as the Linux
    /// port always does, with a 6.86" verified on hardware.
    #[must_use]
    pub fn keeping_hid(mut self) -> Self {
        self.switches = false;
        self
    }

    /// Where the panel tells who it is at every opening.
    #[must_use]
    pub fn identity(&self) -> IdentitySlot {
        self.identity.clone()
    }

    fn open_chizhu(
        &mut self,
        context: RunContext<'_>,
    ) -> Result<(Channel, Identity, Claim), PanelError> {
        let (device, claim) = self.links.chizhu(&self.config.device_id)?;
        // Interface 0: the opener selects configuration 1 only if it must.
        let mut bulk = self.links.opener.open_bulk(&device, 0, OPEN_TIMEOUT)?;
        let (out, into) = chizhu_link::endpoints(bulk.as_ref());
        let saved = self.config.model;
        let identity = chizhu_link::introduce(bulk.as_mut(), (out, into), saved, context)?;
        settle(context)?;
        Ok((Channel::ChiZhu { bulk, out }, identity, claim))
    }

    fn open_trofeo(
        &mut self,
        saved: &'static ThermalrightModel,
        context: RunContext<'_>,
    ) -> Result<(Channel, Identity, Claim), PanelError> {
        let (device, panels, claim) = self.links.trofeo(&self.config.location)?;
        let mut hid = self.links.opener.open_hid(&device, OPEN_TIMEOUT)?;
        let identity = trofeo_link::greet(hid.as_mut(), saved, context)?;
        settle(context)?;
        let bulk = match self.switches {
            true => bulk_of(&mut self.links, &device, panels),
            false => None,
        };
        let channel = match bulk {
            Some((bulk, out)) => Channel::Switched {
                bulk,
                out,
                _hid: hid,
            },
            None => Channel::Hid(hid),
        };
        Ok((channel, identity, claim))
    }
}

fn settle(context: RunContext<'_>) -> Result<(), PanelError> {
    let passed = context.wait(SETTLE);
    passed.then_some(()).ok_or(PanelError::Stopped)
}

impl PanelDriver for ThermalrightDriver {
    fn recognizes(&self, info: &DeviceInfo) -> bool {
        match self.family {
            Family::ChiZhu => chizhu_at(info, &self.config.device_id),
            Family::Trofeo(_) => is_trofeo_hid(info),
        }
    }

    fn lifecycle_policy(&self) -> LifecyclePolicy {
        LifecyclePolicy::supervised()
    }

    fn open(
        &mut self,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        if context.stop.is_stopped() {
            return Err(PanelError::Stopped);
        }
        let (channel, identity, claim) = match self.family {
            Family::ChiZhu => self.open_chizhu(context)?,
            Family::Trofeo(saved) => self.open_trofeo(saved, context)?,
        };
        let model = identity.model;
        self.identity.set(identity);
        let picture = Picture {
            encoder: self.encoder.clone(),
            pixels: model.pixels,
            mask: self.config.mask.clone(),
            half_turned: model.enum_name == "LevitaVision360",
        };
        let look = Look {
            brightness: settings.brightness.min(100),
            quality: settings.jpeg_quality,
            rotation: settings.rotation,
        };
        let pictures = Prepared::new(picture, look);
        Ok(Box::new(ThermalrightSession::new(
            channel, model, pictures, claim,
        )))
    }
}
