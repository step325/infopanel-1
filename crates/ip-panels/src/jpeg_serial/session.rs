//! One open serial panel.

use std::sync::Arc;
use std::time::Duration;

use ip_frame::Frame;

use super::JpegSerialModel;
use super::command::{KEEP_ALIVE, LIGHT, TERMINATOR, jl_command, jl_envelope};
use super::picture::Picture;
use super::port::Port;
use crate::prepared::Prepared;
use crate::{ExitBudget, PanelDescription, PanelError, PanelSession, RunContext, SharedPreparer};

/// Silence after which something is said, so that the panel does not fall back
/// to its boot animation (`JDT:159-191`, `JLDT:183-192`).
const QUIET: Duration = Duration::from_millis(1000);

pub(super) struct JpegSerialSession {
    pub port: Port,
    pub model: JpegSerialModel,
    pub description: PanelDescription,
    pub pictures: Arc<Prepared<Picture>>,
    /// The last JPEG, which the DS916 is sent again.
    pub last: Option<Arc<Vec<u8>>>,
}

impl JpegSerialSession {
    fn keep_alive(&mut self, context: RunContext<'_>) -> Result<(), PanelError> {
        self.port.send(&[&jl_command(KEEP_ALIVE, &[])], context)
    }

    /// The bare file for the DS916; a keep-alive, then the envelope and the end
    /// mark for a JL.
    fn write(&mut self, jpeg: &[u8], context: RunContext<'_>) -> Result<(), PanelError> {
        if !self.model.is_jl() {
            return self.port.send(&[jpeg], context);
        }
        let envelope = jl_envelope(jpeg)?;
        self.keep_alive(context)?;
        self.port.send(&[&envelope, &TERMINATOR], context)
    }
}

impl PanelSession for JpegSerialSession {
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
        self.port.intact()?;
        self.description.require_taken(frame)?;
        let jpeg = self.pictures.of(frame)?;
        self.write(&jpeg, context)?;
        self.last = Some(jpeg);
        Ok(())
    }

    fn idle(&mut self, context: RunContext<'_>) -> Result<(), PanelError> {
        self.port.intact()?;
        if context.clock.now() < self.port.silent_at(QUIET) {
            return Ok(());
        }
        if self.model.is_jl() {
            return self.keep_alive(context);
        }
        match self.last.clone() {
            Some(jpeg) => self.write(&jpeg, context),
            None => Ok(()),
        }
    }

    fn idle_deadline(&self) -> Option<Duration> {
        // A DS916 that has had no picture has nothing to repeat.
        let speaks = self.model.is_jl() || self.last.is_some();
        speaks.then(|| self.port.silent_at(QUIET))
    }

    fn blank_when_empty(&self) -> bool {
        true
    }

    fn set_brightness(&mut self, percent: u8, context: RunContext<'_>) -> Result<(), PanelError> {
        self.port.intact()?;
        let level = percent.min(100);
        // The pixels are dimmed for both, the backlight of a JL too.
        self.pictures.change(|look| look.brightness = level);
        match self.model.is_jl() {
            true => self.port.send(&[&jl_command(LIGHT, &[level])], context),
            false => Ok(()),
        }
    }

    fn set_jpeg_quality(&mut self, quality: u8) {
        self.pictures.change(|look| look.quality = quality);
    }

    fn close(mut self: Box<Self>, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        match self.model.is_jl() {
            true => self.port.goodbye(budget),
            // No command of exit is known for the DS916.
            false => Ok(()),
        }
    }
}
