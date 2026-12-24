//! What the panel has been told so far.

use std::sync::Arc;

use ip_frame::{Frame, Rotation};

use crate::{PanelError, PanelSession, PanelSettings, RepeatPolicy, RunContext};

/// What became of a frame offered to the panel.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Fate {
    /// It left.
    Sent,
    /// Too large for the panel: offered again, it would only fail again.
    Unfit,
    /// The encoder failed, which may not happen again.
    Unencoded,
}

pub(super) struct Shown {
    brightness: u8,
    rotation: Rotation,
    jpeg_quality: Option<u8>,
    /// Revision of the choices of the session.
    options: u64,
    /// Version of the last frame that left or was given up.
    version: Option<u64>,
    /// Whether that frame was given up.
    given_up: bool,
    /// Whether the last frame offered was not encoded.
    failing: bool,
    /// The black picture, the same frame every time so that it is made once.
    blank: Option<Arc<Frame>>,
}

impl Shown {
    /// A panel just opened at `brightness`.
    pub(super) fn new(brightness: u8) -> Self {
        Self {
            brightness,
            rotation: Rotation::None,
            jpeg_quality: None,
            options: 0,
            version: None,
            given_up: false,
            failing: false,
            blank: None,
        }
    }

    /// Passes the changes of the live settings on; any of them, and any of the
    /// choices of the session, makes the next frame due even if its content is
    /// the same.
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
        if session.options_revision() != self.options {
            self.options = session.options_revision();
            self.version = None;
        }
        Ok(())
    }

    /// What to offer when the feed has nothing: black for the sessions that
    /// want it, else nothing. It goes the way of any frame, where the C# encodes
    /// its black at quality 50 (Thermaltake, serial JPEG) and past the mask and
    /// the crop (Thermalright): other bytes, the same black screen.
    pub(super) fn blank(
        &mut self,
        session: &dyn PanelSession,
    ) -> Result<Option<Arc<Frame>>, PanelError> {
        if !session.blank_when_empty() {
            return Ok(None);
        }
        if self.blank.is_none() {
            let shape = session.description();
            let black = Frame::black(shape.width, shape.height, shape.format)?;
            self.blank = Some(Arc::new(black));
        }
        Ok(self.blank.clone())
    }

    /// Whether `frame` is to be offered. One given up is not offered again,
    /// which would only fail again, until it or a setting changes.
    pub(super) fn is_due(&self, session: &dyn PanelSession, frame: &Frame) -> bool {
        let new = self.version != Some(frame.version());
        let repeat = session.description().repeat;
        new || (!self.given_up && (repeat == RepeatPolicy::Resend || session.wants_frame()))
    }

    /// Takes note of what became of the frame offered; one not encoded stays
    /// due. False for a failure of the encoder already told.
    pub(super) fn offered(&mut self, frame: &Frame, fate: Fate) -> bool {
        let unencoded = fate == Fate::Unencoded;
        let told = unencoded && self.failing;
        self.failing = unencoded;
        self.version = (!unencoded).then(|| frame.version());
        self.given_up = fate == Fate::Unfit;
        !told
    }
}
