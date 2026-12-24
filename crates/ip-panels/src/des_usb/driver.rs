//! The driver of one saved screen of either family.

use ip_transport::{DeviceEnumerator, DeviceInfo, DeviceOpener, Timeout, TransportKind, WallTime};

use super::discovery::LIST_TIMEOUT;
use super::link::Link;
use super::pictures::Pictures;
use super::session::DesUsbSession;
use super::stamp::{TimeBase, lian_li_origin};
use super::{DesUsbModel, Family, SharedEncoder};
use crate::{PanelDriver, PanelError, PanelSession, RunContext};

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
    frame_rate: u8,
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
            frame_rate: 30,
            origin: None,
        }
    }

    /// The frame rate a Lian Li is told at its start, kept within 1-60.
    #[cfg(feature = "lianli")]
    pub(crate) fn with_frame_rate(mut self, frame_rate: u32) -> Self {
        self.frame_rate = frame_rate.clamp(1, 60) as u8;
        self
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

    fn open(
        &mut self,
        brightness: u8,
        context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        let device = self.find()?;
        let link = Link {
            // Interface 0: the opener selects configuration 1 only if it must.
            bulk: self.links.opener.open_bulk(&device, 0, OPEN_TIMEOUT)?,
            family: self.family,
            base: self.time_base(context.clock.wall_time()),
        };
        let pictures = Pictures::new(self.encoder.clone(), self.family.picture_limit());
        let mut session = DesUsbSession::new(link, pictures, self.model);
        session.start(brightness, self.model, self.frame_rate, context)?;
        Ok(Box::new(session))
    }
}
