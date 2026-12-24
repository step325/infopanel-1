//! The driver of one saved panel.

use std::time::Duration;

use ip_transport::DeviceInfo;

use super::family::{Family, Ways};
use super::opened::Opened;
use super::options::PictureOptions;
use super::picture::{Look, Picture};
use super::session::ThermalrightSession;
use super::{IdentitySlot, MaskOverlays, ThermalrightLinks, ThermalrightModel};
use crate::claims::Claim;
use crate::prepared::Prepared;
use crate::{
    LifecyclePolicy, PanelDriver, PanelError, PanelSession, PanelSettings, RunContext,
    SharedEncoder,
};

/// The ten seconds the C# waits when it cannot reach a panel (`TDT:47-48`), and
/// the 1.3 s of its supervisor that follow.
const UNREACHED_WAIT: Duration = Duration::from_millis(11_300);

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

/// Drives one Thermalright panel.
pub struct ThermalrightDriver {
    config: ThermalrightConfig,
    family: Family,
    links: ThermalrightLinks,
    encoder: SharedEncoder,
    identity: IdentitySlot,
    options: PictureOptions,
    ways: Ways,
    /// Whether the last opening could not reach the device.
    unreached: bool,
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
        let options = PictureOptions::new(config.mask.clone(), config.flicker_fix);
        let ways = Ways {
            switches: true,
            whole: false,
        };
        Self {
            config,
            family,
            links,
            encoder,
            identity: IdentitySlot::default(),
            options,
            ways,
            unreached: false,
            _saved: saved,
        }
    }

    /// The same driver leaving the pictures of a Trofeo on HID, as the Linux
    /// port always does, with a 6.86" verified on hardware.
    #[must_use]
    pub fn keeping_hid(mut self) -> Self {
        self.ways.switches = false;
        self
    }

    /// The same driver writing each LY picture in one transfer with a deadline
    /// of 2 s, as the Linux port does, with the 9.16" and 11.3" verified on
    /// hardware. The bytes are the same; the LY1 is not changed by it.
    #[must_use]
    pub fn writing_whole(mut self) -> Self {
        self.ways.whole = true;
        self
    }

    /// Where the panel tells who it is at every opening.
    #[must_use]
    pub fn identity(&self) -> IdentitySlot {
        self.identity.clone()
    }

    /// The mask and the Flicker Fix, to change them while the panel runs.
    #[must_use]
    pub fn picture_options(&self) -> PictureOptions {
        self.options.clone()
    }

    /// Opens the panel and remembers the model that answered, as the C# does by
    /// saving it (`TDT:781`, `:1097`).
    fn reach(&mut self, context: RunContext<'_>) -> Result<Opened, PanelError> {
        let mut reached = false;
        let (links, config) = (&mut self.links, &self.config);
        let opened = self
            .family
            .open(links, config, self.ways, &mut reached, context);
        self.unreached = !reached;
        let opened = opened?;
        let model = opened.identity.model;
        self.config.model = Some(model);
        self.family = self.family.knowing(model);
        Ok(opened)
    }

    /// What makes the bytes of the frames of this opening.
    fn pictures(&self, opened: &Opened, settings: PanelSettings) -> Prepared<Picture> {
        let model = opened.identity.model;
        let picture = Picture {
            encoder: self.encoder.clone(),
            pixels: model.pixels,
            half_turned: model.enum_name == "LevitaVision360",
            limit: opened.shape.limit,
            crop: opened.shape.crop,
        };
        let mut look = Look {
            brightness: settings.brightness.min(100),
            quality: settings.jpeg_quality,
            rotation: settings.rotation,
            mask: None,
            flicker_fix: false,
        };
        self.options.apply(&mut look);
        Prepared::new(picture, look)
    }
}

impl PanelDriver for ThermalrightDriver {
    fn recognizes(&self, info: &DeviceInfo) -> bool {
        self.family.recognizes(info, &self.config.device_id)
    }

    fn lifecycle_policy(&self) -> LifecyclePolicy {
        LifecyclePolicy::supervised()
    }

    fn retry_delay(&self) -> Option<Duration> {
        self.unreached.then_some(UNREACHED_WAIT)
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
        self.identity.set(opened.identity.clone());
        self.options.opened(opened.shape.height, opened.shape.crop);
        let pictures = self.pictures(&opened, settings);
        Ok(Box::new(ThermalrightSession::new(
            opened,
            pictures,
            self.options.clone(),
        )))
    }
}
