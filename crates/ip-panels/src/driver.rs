//! What every panel family offers to the lifecycle.

use std::sync::Arc;
use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};
use ip_transport::DeviceInfo;

use crate::{Cadence, ExitBudget, LifecyclePolicy, PanelError, PanelSettings, RunContext};

/// The slow part of a frame, which the drawing side may do ahead, so that it
/// runs beside the transfer and not inside it (the render task of the C#).
pub trait FramePreparer: Send + Sync {
    /// Prepares `frame`; a send of the same frame then only transfers it. That
    /// send reports a failure: a picture that does not fit is kept as such, and
    /// anything that may pass is tried again.
    fn prepare(&self, frame: &Frame);
}

/// A preparer as the drawing side holds it.
pub type SharedPreparer = Arc<dyn FramePreparer>;

/// What to do with a picture identical to the one on the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatPolicy {
    /// Send it again: the panel takes a slow stream for a stopped one.
    Resend,
    /// Send nothing: the panel keeps showing it.
    Skip,
}

/// The model of an open panel: what it takes and how fast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelDescription {
    /// Name of the model.
    pub model: &'static str,
    /// Width of the frames in pixels.
    pub width: u32,
    /// Height of the frames in pixels.
    pub height: u32,
    /// Pixel format of the frames.
    pub format: PixelFormat,
    /// Alpha type of the frames.
    pub alpha: AlphaType,
    /// Whether unchanged pictures are sent again.
    pub repeat: RepeatPolicy,
    /// Pace of the frames.
    pub cadence: Cadence,
    /// Largest encoded frame the panel takes, for those fed with JPEG.
    pub max_frame_bytes: Option<usize>,
    /// Highest frame rate.
    pub max_fps: u32,
}

#[cfg(any(
    feature = "jpeg-serial",
    feature = "ms9132",
    feature = "thermalright",
    feature = "thermaltake"
))]
impl PanelDescription {
    /// Refuses a frame that is not what the description asks for.
    pub(crate) fn require_taken(&self, frame: &Frame) -> Result<(), PanelError> {
        frame.require_size(self.width, self.height)?;
        match (frame.format(), frame.alpha()) == (self.format, self.alpha) {
            true => Ok(()),
            false => Err(PanelError::Format),
        }
    }
}

/// What the renderer has to produce. It fits and rotates the picture; the
/// drivers never scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FramePlan {
    /// Width in pixels, after the rotation.
    pub width: u32,
    /// Height in pixels, after the rotation.
    pub height: u32,
    /// Pixel format.
    pub format: PixelFormat,
    /// Alpha type.
    pub alpha: AlphaType,
    /// Turn applied to the profile while fitting it.
    pub rotation: Rotation,
}

/// The driver of one configured panel.
pub trait PanelDriver: Send {
    /// Whether a listed device may be a panel of this family.
    fn recognizes(&self, info: &DeviceInfo) -> bool;

    /// How the panel is opened again after a failure.
    fn lifecycle_policy(&self) -> LifecyclePolicy {
        LifecyclePolicy::default()
    }

    /// The wait before the next opening, in place of that of the policy, when
    /// the last opening failed in a way worth another one.
    fn retry_delay(&self) -> Option<Duration> {
        None
    }

    /// Finds the configured panel, opens it and performs the handshake, with
    /// the `settings` of this moment. Answers [`PanelError::Stopped`] if the stop is
    /// raised meanwhile, after undoing what it had started on the panel.
    fn open(
        &mut self,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError>;
}

/// One open panel. Dropping it closes the device without the exit sequence.
pub trait PanelSession: Send {
    /// The model that answered.
    fn description(&self) -> &PanelDescription;

    /// The frames to render for a rotation. A family that rotates in hardware
    /// overrides it; none of InfoPanel does.
    fn frame_plan(&self, rotation: Rotation) -> FramePlan {
        let description = self.description();
        FramePlan {
            width: description.width,
            height: description.height,
            format: description.format,
            alpha: description.alpha,
            rotation,
        }
    }

    /// Does the slow work of `frame`, so that [`PanelSession::send`] only
    /// transfers it. Called before the send is timed.
    fn prepare(&mut self, _frame: &Frame) -> Result<(), PanelError> {
        Ok(())
    }

    /// What the drawing side may use to prepare frames on its own thread; none
    /// for the panels whose frames need no work.
    fn preparer(&self) -> Option<SharedPreparer> {
        None
    }

    /// Shows a frame. A frame of another size or format is an error. A picture
    /// that cannot be brought under the limit of the panel is
    /// [`ip_frame::JpegError::TooLarge`] and leaves the panel as it was.
    fn send(&mut self, frame: &Frame, context: RunContext<'_>) -> Result<(), PanelError>;

    /// Whether the panel wants the picture sent again even if it has not
    /// changed, after failing to take it whole.
    fn wants_frame(&self) -> bool {
        false
    }

    /// Changes when a choice that changes the bytes of the frames, made
    /// outside the settings, does: the next frame is then due even if its
    /// content is the same or it was given up.
    fn options_revision(&self) -> u64 {
        0
    }

    /// Called on every turn of the loop in which no picture leaves, for the
    /// panels that go back to their own animation when left in silence.
    fn idle(&mut self, _context: RunContext<'_>) -> Result<(), PanelError> {
        Ok(())
    }

    /// The moment of the clock at which [`PanelSession::idle`] will have
    /// something to say, so that the wait between two turns does not run past
    /// it. None for the panels silence does not bother.
    fn idle_deadline(&self) -> Option<Duration> {
        None
    }

    /// Whether a black picture leaves in place of the missing one while the
    /// feed has nothing to show, as the C# does for these panels.
    fn blank_when_empty(&self) -> bool {
        false
    }

    /// Changes the brightness, in percent.
    fn set_brightness(&mut self, percent: u8, context: RunContext<'_>) -> Result<(), PanelError>;

    /// Changes the quality of the pictures, for the panels fed with JPEG.
    fn set_jpeg_quality(&mut self, _quality: u8) {}

    /// Sends the exit sequence within `budget` and closes the panel.
    fn close(self: Box<Self>, budget: &ExitBudget<'_>) -> Result<(), PanelError>;
}
