//! One open panel. Thermalright has no command of exit: closing only closes.

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};

use super::channel::Channel;
use super::claims::Claim;
use super::picture::Picture;
use super::{MAX_JPEG_BYTES, Pixels, ThermalrightModel};
use crate::prepared::Prepared;
use crate::{
    Cadence, ExitBudget, FramePlan, PanelDescription, PanelError, PanelSession, RepeatPolicy,
    RunContext, SharedPreparer,
};

pub(super) struct ThermalrightSession {
    /// Declared before the claim: the device closes before its path is freed.
    channel: Channel,
    model: &'static ThermalrightModel,
    description: PanelDescription,
    pictures: Arc<Prepared<Picture>>,
    /// The first failure of a write: nothing more is written.
    broken: Option<PanelError>,
    _claim: Claim,
}

fn describe(model: &ThermalrightModel) -> PanelDescription {
    let jpeg = model.pixels == Pixels::Jpeg;
    PanelDescription {
        model: model.name,
        width: model.width,
        height: model.height,
        format: PixelFormat::Rgba8888,
        alpha: AlphaType::Opaque,
        // The C# draws and sends at every period, changed or not.
        repeat: RepeatPolicy::Resend,
        // Drawing and sending run side by side: only the target rate paces.
        cadence: Cadence {
            send_time_percent: 0,
        },
        max_frame_bytes: jpeg.then_some(MAX_JPEG_BYTES),
        max_fps: 60,
    }
}

impl ThermalrightSession {
    pub(super) fn new(
        channel: Channel,
        model: &'static ThermalrightModel,
        pictures: Prepared<Picture>,
        claim: Claim,
    ) -> Self {
        Self {
            channel,
            model,
            description: describe(model),
            pictures: Arc::new(pictures),
            broken: None,
            _claim: claim,
        }
    }

    fn require_taken(&self, frame: &Frame) -> Result<(), PanelError> {
        frame.require_size(self.description.width, self.description.height)?;
        let expected = (self.description.format, self.description.alpha);
        match (frame.format(), frame.alpha()) == expected {
            true => Ok(()),
            false => Err(PanelError::Format),
        }
    }
}

impl PanelSession for ThermalrightSession {
    fn description(&self) -> &PanelDescription {
        &self.description
    }

    fn frame_plan(&self, rotation: Rotation) -> FramePlan {
        // The mask of the next frames is that of their rotation.
        self.pictures.change(|look| look.rotation = rotation);
        FramePlan {
            width: self.description.width,
            height: self.description.height,
            format: self.description.format,
            alpha: self.description.alpha,
            rotation,
        }
    }

    fn prepare(&mut self, frame: &Frame) -> Result<(), PanelError> {
        self.require_taken(frame)?;
        self.pictures.of(frame)?;
        Ok(())
    }

    fn preparer(&self) -> Option<SharedPreparer> {
        Some(self.pictures.clone())
    }

    fn send(&mut self, frame: &Frame, context: RunContext<'_>) -> Result<(), PanelError> {
        if let Some(error) = &self.broken {
            return Err(error.clone());
        }
        self.require_taken(frame)?;
        let data = self.pictures.of(frame)?;
        let sent = self.channel.send(self.model, &data, context);
        self.broken = sent.clone().err();
        sent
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

    fn close(self: Box<Self>, _: &ExitBudget<'_>) -> Result<(), PanelError> {
        Ok(())
    }
}
