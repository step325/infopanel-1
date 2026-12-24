//! What the panel has been told so far.

use ip_frame::{Frame, Rotation};

use crate::{PanelError, PanelSession, PanelSettings, RepeatPolicy, RunContext};

pub(super) struct Shown {
    brightness: u8,
    rotation: Rotation,
    jpeg_quality: Option<u8>,
    /// Version of the last frame offered to the panel.
    version: Option<u64>,
    /// Whether that frame was given up.
    given_up: bool,
}

impl Shown {
    /// A panel just opened at `brightness`.
    pub(super) fn new(brightness: u8) -> Self {
        Self {
            brightness,
            rotation: Rotation::None,
            jpeg_quality: None,
            version: None,
            given_up: false,
        }
    }

    /// Passes the changes of the live settings on; any of them makes the next
    /// frame due even if its content is the same.
    pub(super) fn apply(
        &mut self,
        session: &mut dyn PanelSession,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<(), PanelError> {
        let brightness = settings.brightness.min(100);
        if brightness != self.brightness {
            session.set_brightness(brightness, context)?;
            self.brightness = brightness;
            self.version = None;
        }
        if settings.rotation != self.rotation {
            self.rotation = settings.rotation;
            self.version = None;
        }
        if self.jpeg_quality != Some(settings.jpeg_quality) {
            session.set_jpeg_quality(settings.jpeg_quality);
            self.jpeg_quality = Some(settings.jpeg_quality);
            self.version = None;
        }
        Ok(())
    }

    /// Whether `frame` is to be offered. One given up is not offered again,
    /// which would only fail again, until it or a setting changes.
    pub(super) fn is_due(&self, session: &dyn PanelSession, frame: &Frame) -> bool {
        let new = self.version != Some(frame.version());
        let repeat = session.description().repeat;
        new || (!self.given_up && (repeat == RepeatPolicy::Resend || session.wants_frame()))
    }

    /// Takes note of the frame offered and of whether it was given up.
    pub(super) fn offered(&mut self, frame: &Frame, given_up: bool) {
        self.version = Some(frame.version());
        self.given_up = given_up;
    }
}
