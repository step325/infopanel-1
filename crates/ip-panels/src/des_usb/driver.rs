//! The driver of one saved screen of either family.

use ip_transport::{DeviceEnumerator, DeviceInfo, DeviceOpener, Timeout, TransportKind, WallTime};

use super::discovery::LIST_TIMEOUT;
use super::link::Link;
use super::pictures::{Jpeg, Pictures};
use super::session::DesUsbSession;
use super::stamp::{TimeBase, lian_li_origin};
use super::{DesUsbModel, Family};
use crate::{
    LifecyclePolicy, PanelDriver, PanelError, PanelSession, PanelSettings, RunContext,
    SharedEncoder,
};

const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);

/// The system as these drivers see it.
pub struct UsbLinks {
    /// Lists the devices.
    pub enumerator: Box<dyn DeviceEnumerator>,
    /// Opens them.
    pub opener: Box<dyn DeviceOpener>,
}

/// Drives the screen saved under one device identifier. Built by
/// `turing_usb::driver` or `lianli::driver`.
pub struct DesUsbDriver {
    family: Family,
    model: &'static DesUsbModel,
    saved_id: String,
    links: UsbLinks,
    encoder: SharedEncoder,
    /// `AppStartTime` of the Lian Li, fixed at the first opening.
    origin: Option<i64>,
}

impl DesUsbDriver {
    pub(crate) fn new(
        family: Family,
        model: &'static DesUsbModel,
        saved_id: &str,
        links: UsbLinks,
        encoder: SharedEncoder,
    ) -> Self {
        Self {
            family,
            model,
            saved_id: saved_id.to_owned(),
            links,
            encoder,
            origin: None,
        }
    }

    fn time_base(&mut self, wall: WallTime) -> TimeBase {
        match self.family {
            Family::TuringUsb => TimeBase::LocalMidnight,
            Family::LianLi => {
                let origin = self.origin.get_or_insert_with(|| lian_li_origin(wall));
                TimeBase::Since(*origin)
            }
        }
    }

    /// The listed device of this model with the saved identifier.
    fn find(&mut self) -> Result<DeviceInfo, PanelError> {
        let enumerator = &mut self.links.enumerator;
        let devices = enumerator.devices(TransportKind::Bulk, LIST_TIMEOUT)?;
        let saved = devices.into_iter().find(|device| {
            self.model.is(device) && device.instance_id.eq_ignore_ascii_case(&self.saved_id)
        });
        saved.ok_or(PanelError::NotFound)
    }
}

impl PanelDriver for DesUsbDriver {
    fn recognizes(&self, info: &DeviceInfo) -> bool {
        self.model.is(info)
    }

    fn lifecycle_policy(&self) -> LifecyclePolicy {
        LifecyclePolicy::supervised()
    }

    fn open(
        &mut self,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        let device = self.find()?;
        let link = Link {
            // Interface 0: the opener selects configuration 1 only if it must.
            bulk: self.links.opener.open_bulk(&device, 0, OPEN_TIMEOUT)?,
            family: self.family,
            base: self.time_base(context.clock.wall_time()),
        };
        let jpeg = Jpeg {
            encoder: self.encoder.clone(),
            limit: self.family.picture_limit(),
        };
        let pictures = Pictures::new(jpeg, 90);
        let mut session = DesUsbSession::new(link, pictures, self.model);
        // `TargetFrameRate`, which only a Lian Li is told, at every start.
        let frame_rate = settings.target_fps.clamp(1, 60) as u8;
        session.start(settings.brightness, self.model, frame_rate, context)?;
        Ok(Box::new(session))
    }
}
