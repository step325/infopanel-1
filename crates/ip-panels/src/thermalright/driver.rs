//! The driver of one saved panel.

use ip_transport::DeviceInfo;

use super::discovery::{bulk_at, is_trofeo_hid, is_usblcd};
use super::opened::Opened;
use super::picture::{Look, Picture};
use super::session::ThermalrightSession;
use super::{
    ALI_USB_ID, CHIZHU_USB_ID, IdentitySlot, LyChip, MaskOverlays, Protocol, ThermalrightLinks,
    ThermalrightModel, Transport, ali_link, chizhu_link, ly_link, scsi_link, trofeo_link,
};
use crate::claims::Claim;
use crate::prepared::Prepared;
use crate::{
    LifecyclePolicy, PanelDriver, PanelError, PanelSession, PanelSettings, RunContext,
    SharedEncoder,
};

/// What the settings file holds of one panel.
#[derive(Debug, Clone)]
pub struct ThermalrightConfig {
    /// `DeviceId`, which names a panel on USB bulk and the kind of a disk.
    pub device_id: String,
    /// `DeviceLocation`, the path that names a Trofeo or a disk.
    pub location: String,
    /// `Model`; none for `Unknown`.
    pub model: Option<&'static ThermalrightModel>,
    /// The overlays of the mask chosen, if any.
    pub mask: Option<MaskOverlays>,
    /// `FlickerFix`: the 9.16" LY panels get 462 rows instead of 480.
    pub flicker_fix: bool,
}

/// The protocol of a saved model; all but ChiZhu keep the model, which the
/// answer may leave in place.
#[derive(Clone, Copy)]
enum Family {
    ChiZhu,
    Trofeo(&'static ThermalrightModel),
    Ly(LyChip, &'static ThermalrightModel),
    Ali(&'static ThermalrightModel),
    Scsi(&'static ThermalrightModel),
}

impl Family {
    fn of(model: Option<&'static ThermalrightModel>) -> Self {
        let Some(model) = model else {
            return Self::ChiZhu;
        };
        match (model.transport, model.protocol) {
            (Transport::Scsi, _) => Self::Scsi(model),
            (Transport::Hid, _) => Self::Trofeo(model),
            (Transport::WinUsb, Protocol::TrofeoBulk) => Self::Ly(LyChip::Ly, model),
            (Transport::WinUsb, Protocol::TrofeoBulkLy1) => Self::Ly(LyChip::Ly1, model),
            (Transport::WinUsb, Protocol::Ali) => Self::Ali(model),
            // No model speaks Trofeo over WinUSB alone (`TDT:883-954`).
            (Transport::WinUsb, Protocol::ChiZhu | Protocol::Trofeo) => Self::ChiZhu,
        }
    }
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
    /// Whether an LY picture leaves in one transfer.
    whole: bool,
    /// Keeps the saved path of a Trofeo or of a disk from being taken by
    /// another driver.
    _saved: Option<Claim>,
}

impl ThermalrightDriver {
    /// The driver of the panel saved in `config`.
    #[must_use]
    pub fn new(
        config: ThermalrightConfig,
        links: ThermalrightLinks,
        encoder: SharedEncoder,
    ) -> Self {
        let family = Family::of(config.model);
        let by_path = matches!(family, Family::Trofeo(_) | Family::Scsi(_));
        let saved = by_path.then(|| links.claims.reserve(&config.location));
        Self {
            config,
            family,
            links,
            encoder,
            identity: IdentitySlot::default(),
            switches: true,
            whole: false,
            _saved: saved,
        }
    }

    /// The same driver leaving the pictures of a Trofeo on HID, as the Linux
    /// port always does, with a 6.86" verified on hardware.
    #[must_use]
    pub fn keeping_hid(mut self) -> Self {
        self.switches = false;
        self
    }

    /// The same driver writing each LY picture in one transfer with a deadline
    /// of 2 s, as the Linux port does, with the 9.16" and 11.3" verified on
    /// hardware. The bytes are the same; the LY1 is not changed by it.
    #[must_use]
    pub fn writing_whole(mut self) -> Self {
        self.whole = true;
        self
    }

    /// Where the panel tells who it is at every opening.
    #[must_use]
    pub fn identity(&self) -> IdentitySlot {
        self.identity.clone()
    }

    fn reach(&mut self, context: RunContext<'_>) -> Result<Opened, PanelError> {
        let (links, config) = (&mut self.links, &self.config);
        match self.family {
            Family::ChiZhu => chizhu_link::open(links, config, context),
            Family::Trofeo(saved) => {
                trofeo_link::open(links, config, saved, self.switches, context)
            }
            Family::Ly(chip, saved) => {
                ly_link::open(links, config, (chip, saved), self.whole, context)
            }
            Family::Ali(saved) => ali_link::open(links, config, saved, context),
            Family::Scsi(saved) => scsi_link::open(links, config, saved, context),
        }
    }
}

impl PanelDriver for ThermalrightDriver {
    fn recognizes(&self, info: &DeviceInfo) -> bool {
        let id = &self.config.device_id;
        match self.family {
            Family::ChiZhu => bulk_at(info, CHIZHU_USB_ID, id),
            Family::Trofeo(_) => is_trofeo_hid(info),
            Family::Ly(chip, _) => bulk_at(info, chip.usb_id(), id),
            Family::Ali(_) => bulk_at(info, ALI_USB_ID, id),
            Family::Scsi(_) => is_usblcd(info),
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
        let opened = self.reach(context)?;
        let model = opened.identity.model;
        self.identity.set(opened.identity);
        let picture = Picture {
            encoder: self.encoder.clone(),
            pixels: model.pixels,
            mask: self.config.mask.clone(),
            half_turned: model.enum_name == "LevitaVision360",
            limit: opened.shape.limit,
            crop: opened.shape.crop.filter(|_| self.config.flicker_fix),
        };
        let look = Look {
            brightness: settings.brightness.min(100),
            quality: settings.jpeg_quality,
            rotation: settings.rotation,
        };
        let pictures = Prepared::new(picture, look);
        Ok(Box::new(ThermalrightSession::new(
            opened.channel,
            model,
            opened.shape,
            pictures,
            opened.claim,
        )))
    }
}
