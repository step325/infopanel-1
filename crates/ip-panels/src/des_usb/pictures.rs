//! The JPEG of the frames, under the limit of the screen.

use std::sync::Arc;

use ip_frame::{
    ByteLimit, Frame, JpegEncoder, JpegError, JpegSettings, QualityDrop, encode_within,
};

/// The encoder of the application, shared by its panels.
pub type SharedEncoder = Arc<dyn JpegEncoder + Send + Sync>;

/// Version of a frame and quality asked for it.
type Key = (u64, u8);

pub(super) struct Pictures {
    encoder: SharedEncoder,
    limit: Option<usize>,
    /// Saved quality of the panel.
    pub quality: u8,
    /// The outcome of the last frame: an unchanged one is not encoded again,
    /// above all when it does not fit.
    last: Option<(Key, Result<Vec<u8>, JpegError>)>,
}

impl Pictures {
    pub(super) fn new(encoder: SharedEncoder, limit: Option<usize>) -> Self {
        Self {
            encoder,
            limit,
            quality: 90,
            last: None,
        }
    }

    /// Encodes at `quality`, lower and lower while the limit is exceeded.
    pub(super) fn encode(&self, frame: &Frame, quality: u8) -> Result<Vec<u8>, JpegError> {
        let settings = JpegSettings::new(quality);
        let Some(max_bytes) = self.limit else {
            return self.encoder.encode(frame, settings);
        };
        let limit = ByteLimit::new(max_bytes, QualityDrop::Jonsbo);
        let fitted = encode_within(self.encoder.as_ref(), frame, settings, limit)?;
        Ok(fitted.data)
    }

    /// The picture of a frame at the saved quality.
    pub(super) fn of(&mut self, frame: &Frame) -> Result<&[u8], JpegError> {
        let key = (frame.version(), self.quality);
        let kept = self.last.take().filter(|(of, _)| *of == key);
        let entry = kept.unwrap_or_else(|| (key, self.encode(frame, self.quality)));
        let (_, outcome) = self.last.insert(entry);
        outcome.as_deref().map_err(Clone::clone)
    }
}
