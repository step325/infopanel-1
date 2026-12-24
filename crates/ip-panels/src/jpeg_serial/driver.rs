//! The driver of one saved serial JPEG panel.

use std::sync::Arc;

use ip_frame::{AlphaType, PixelFormat};
use ip_transport::{DeviceInfo, Timeout};

use super::discovery::JpegSerialLinks;
use super::picture::{Look, Picture};
use super::port::Port;
use super::session::JpegSerialSession;
use super::{JpegSerialIdentity, JpegSerialModel, greet, is_port_of};
use crate::prepared::Prepared;
use crate::{
    Cadence, PanelDescription, PanelDriver, PanelError, PanelSession, PanelSettings, RepeatPolicy,
    RunContext, SharedEncoder, Slot,
};

const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);
/// Our limit on the size a panel says: the C# believes any.
const LARGEST_SIDE: u32 = 4096;

/// What the settings file holds of one panel.
#[derive(Debug, Clone)]
pub struct JpegSerialConfig {
    /// `Model`.
    pub model: JpegSerialModel,
    /// `DeviceId`.
    pub device_id: String,
    /// `DeviceLocation`, the COM port.
    pub port: String,
    /// Whether the products of other brands are taken for a JL.
    pub oem_pids: bool,
}

/// Drives one DS916 or Jungle Leopard panel.
pub struct JpegSerialDriver {
    config: JpegSerialConfig,
    links: JpegSerialLinks,
    encoder: SharedEncoder,
    identity: Slot<JpegSerialIdentity>,
}

/// The size the panel says, if it is one; else that of the model.
fn size_of(model: JpegSerialModel, said: (i64, i64)) -> (u32, u32) {
    let side = |value: i64| {
        let value = u32::try_from(value).ok()?;
        (1..=LARGEST_SIDE).contains(&value).then_some(value)
    };
    side(said.0).zip(side(said.1)).unwrap_or(model.size())
}

fn describe(model: JpegSerialModel, width: u32, height: u32) -> PanelDescription {
    PanelDescription {
        model: model.name(),
        width,
        height,
        format: PixelFormat::Rgba8888,
        alpha: AlphaType::Opaque,
        // The render thread of the C# gives a picture at every period.
        repeat: RepeatPolicy::Resend,
        cadence: Cadence {
            send_time_percent: 0,
        },
        max_frame_bytes: Some(model.max_jpeg_bytes()),
        max_fps: 60,
    }
}

impl JpegSerialDriver {
    /// The driver of the panel saved in `config`.
    #[must_use]
    pub fn new(config: JpegSerialConfig, links: JpegSerialLinks, encoder: SharedEncoder) -> Self {
        Self {
            config,
            links,
            encoder,
            identity: Slot::default(),
        }
    }

    /// Where the panel tells who it is at every opening.
    #[must_use]
    pub fn identity(&self) -> Slot<JpegSerialIdentity> {
        self.identity.clone()
    }

    fn port(&mut self, context: RunContext<'_>) -> Result<Port, PanelError> {
        let config = &self.config;
        let device = self.links.resolve(
            config.model,
            config.oem_pids,
            &config.device_id,
            &config.port,
        )?;
        let settings = config.model.settings();
        let opener = &mut self.links.opener;
        let transport = opener.open_serial(&device, &settings, OPEN_TIMEOUT)?;
        Ok(Port::new(transport, context.clock.now()))
    }

    fn greet(
        &self,
        port: &mut Port,
        brightness: u8,
        context: RunContext<'_>,
    ) -> Result<JpegSerialIdentity, PanelError> {
        let model = self.config.model;
        if !model.is_jl() {
            let said = greet::ds916(port, context)?;
            let (width, height) = size_of(model, (said.width.into(), said.height.into()));
            return Ok(JpegSerialIdentity {
                model: Some(said.model),
                serial: Some(said.serial),
                version: None,
                width,
                height,
            });
        }
        let said = greet::jl(port, brightness, context)?;
        let (width, height) = size_of(model, (said.width.into(), said.height.into()));
        Ok(JpegSerialIdentity {
            model: said.model,
            serial: said.uid,
            version: said.version,
            width,
            height,
        })
    }
}

impl PanelDriver for JpegSerialDriver {
    fn recognizes(&self, info: &DeviceInfo) -> bool {
        is_port_of(info, self.config.model, self.config.oem_pids)
    }

    fn open(
        &mut self,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        if context.stop.is_stopped() {
            return Err(PanelError::Stopped);
        }
        let brightness = settings.brightness.min(100);
        let mut port = self.port(context)?;
        let identity = self.greet(&mut port, brightness, context)?;
        let model = self.config.model;
        let description = describe(model, identity.width, identity.height);
        self.identity.set(identity);
        let picture = Picture {
            encoder: self.encoder.clone(),
            limit: model.max_jpeg_bytes(),
        };
        let look = Look {
            brightness,
            quality: settings.jpeg_quality,
        };
        Ok(Box::new(JpegSerialSession {
            port,
            model,
            description,
            pictures: Arc::new(Prepared::new(picture, look)),
            last: None,
        }))
    }
}
