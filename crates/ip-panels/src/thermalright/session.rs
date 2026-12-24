//! One open panel. Thermalright has no command of exit: closing only closes.

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};

use super::channel::Channel;
use super::opened::{Opened, Shape};
use super::options::PictureOptions;
use super::picture::Picture;
use super::{Pixels, ThermalrightModel};
use crate::claims::Claim;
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
    options: PictureOptions,
    /// The first failure of a write: nothing more is written.
    broken: Option<PanelError>,
    _claim: Claim,
}

fn describe(model: &ThermalrightModel, shape: Shape) -> PanelDescription {
    let jpeg = model.pixels == Pixels::Jpeg;
    PanelDescription {
        model: model.name,
        width: shape.width,
        height: shape.height,
        format: PixelFormat::Rgba8888,
        alpha: AlphaType::Opaque,
        // The C# draws and sends at every period, changed or not.
        repeat: RepeatPolicy::Resend,
        // Drawing and sending run side by side: only the target rate paces.
        cadence: Cadence {
            send_time_percent: 0,
        },
        max_frame_bytes: jpeg.then_some(shape.limit),
        max_fps: 60,
    }
}

impl ThermalrightSession {
    pub(super) fn new(
        opened: Opened,
        pictures: Prepared<Picture>,
        options: PictureOptions,
    ) -> Self {
        let model = opened.identity.model;
        Self {
            channel: opened.channel,
            model,
            description: describe(model, opened.shape),
            pictures: Arc::new(pictures),
            options,
            broken: None,
            _claim: opened.claim,
        }
    }

    /// The mask and the Flicker Fix of now, for the pictures that follow.
    fn follow_options(&self) {
        self.pictures.change(|look| self.options.apply(look));
    }
}

impl PanelSession for ThermalrightSession {
    fn description(&self) -> &PanelDescription {
        &self.description
    }

    fn frame_plan(&self, rotation: Rotation) -> FramePlan {
        // The mask of the next frames is that of their rotation.
        self.pictures.change(|look| look.rotation = rotation);
        self.follow_options();
        FramePlan {
            width: self.description.width,
            height: self.description.height,
            format: self.description.format,
            alpha: self.description.alpha,
            rotation,
        }
    }

    fn prepare(&mut self, frame: &Frame) -> Result<(), PanelError> {
        self.description.require_taken(frame)?;
        self.follow_options();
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
        self.description.require_taken(frame)?;
        self.follow_options();
        let data = self.pictures.of(frame)?;
        let sent = self.channel.send(self.model, &data, context);
        self.broken = sent.clone().err();
        sent
    }

    fn options_revision(&self) -> u64 {
        self.options.revision()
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

    fn close(self: Box<Self>, _: &ExitBudget<'_>) -> Result<(), PanelError> {
        Ok(())
    }
}
