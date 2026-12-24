//! One open panel and the bytes of its frames (`TTD:181-252`).

use std::sync::Arc;

use ip_frame::{AlphaType, Dimming, Frame, JpegSettings, PixelFormat};

use super::ThermaltakeModel;
use super::port::Port;
use crate::claims::Claim;
use crate::prepared::{Prepared, Recipe};
use crate::{
    Cadence, ExitBudget, PanelDescription, PanelError, PanelSession, RepeatPolicy, RunContext,
    SharedEncoder, SharedPreparer,
};

/// The settings that change the bytes of a frame.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Look {
    pub brightness: u8,
    pub quality: u8,
}

struct Picture(SharedEncoder);

impl Recipe for Picture {
    type Look = Look;

    /// Brightness, then JPEG. The C# knows no limit of size for these panels.
    fn make(&self, frame: &Frame, look: Look) -> Result<Vec<u8>, PanelError> {
        let mut dimmed = frame.clone();
        dimmed.dim(Dimming::ColorMatrix, look.brightness)?;
        Ok(self.0.encode(&dimmed, JpegSettings::new(look.quality))?)
    }
}

pub(super) struct ThermaltakeSession {
    /// Declared before the claim: the device closes before it is freed.
    port: Port,
    description: PanelDescription,
    pictures: Arc<Prepared<Picture>>,
    _claim: Claim,
}

impl ThermaltakeSession {
    pub(super) fn new(
        port: Port,
        model: &'static ThermaltakeModel,
        encoder: SharedEncoder,
        look: Look,
        claim: Claim,
    ) -> Self {
        let description = PanelDescription {
            model: model.name,
            width: model.width,
            height: model.height,
            format: PixelFormat::Rgba8888,
            alpha: AlphaType::Opaque,
            repeat: RepeatPolicy::Resend,
            // Drawing and sending run side by side: only the target rate paces.
            cadence: Cadence {
                send_time_percent: 0,
            },
            max_frame_bytes: None,
            max_fps: 60,
        };
        Self {
            port,
            description,
            pictures: Arc::new(Prepared::new(Picture(encoder), look)),
            _claim: claim,
        }
    }
}

impl PanelSession for ThermaltakeSession {
    fn description(&self) -> &PanelDescription {
        &self.description
    }

    fn prepare(&mut self, frame: &Frame) -> Result<(), PanelError> {
        self.description.require_taken(frame)?;
        self.pictures.of(frame)?;
        Ok(())
    }

    fn preparer(&self) -> Option<SharedPreparer> {
        Some(self.pictures.clone())
    }

    fn send(&mut self, frame: &Frame, context: RunContext<'_>) -> Result<(), PanelError> {
        self.description.require_taken(frame)?;
        let jpeg = self.pictures.of(frame)?;
        self.port.picture(&jpeg, context)
    }

    fn blank_when_empty(&self) -> bool {
        true
    }

    fn set_brightness(&mut self, percent: u8, _: RunContext<'_>) -> Result<(), PanelError> {
        // Software only: the pictures are dimmed.
        self.pictures
            .change(|look| look.brightness = percent.min(100));
        Ok(())
    }

    fn set_jpeg_quality(&mut self, quality: u8) {
        self.pictures.change(|look| look.quality = quality);
    }

    fn close(mut self: Box<Self>, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        self.port.goodbye(budget)
    }
}
