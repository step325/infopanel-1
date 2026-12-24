//! Lowering the quality until the picture fits the buffer of the panel.

use super::{JpegEncoder, JpegError, JpegSettings};
use crate::Frame;

/// Where the extra attempts stop; below it the picture is unreadable.
const MIN_QUALITY: u8 = 10;

/// How a driver family walks down the quality scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityDrop {
    /// Jonsbo and JL: steps of 15, pausing at 30.
    Jonsbo,
    /// Thermalright: steps of 5.
    Thermalright,
}

/// A hard limit on the size of a JPEG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteLimit {
    /// Largest accepted size.
    pub max_bytes: usize,
    /// Order of the attempts.
    pub drop: QualityDrop,
    /// Last quality tried before giving up.
    pub min_quality: u8,
}

/// A JPEG that respects its limit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodedJpeg {
    /// The file.
    pub data: Vec<u8>,
    /// Quality that produced it.
    pub quality: u8,
}

impl ByteLimit {
    /// A limit that gives up below quality 10.
    pub fn new(max_bytes: usize, drop: QualityDrop) -> Self {
        Self {
            max_bytes,
            drop,
            min_quality: MIN_QUALITY,
        }
    }

    /// The quality to try after `quality`, if any.
    fn lower(self, quality: u8) -> Option<u8> {
        let min = self.min_quality.max(1);
        if quality <= min {
            return None;
        }
        let (step, pause) = match self.drop {
            QualityDrop::Jonsbo => (15, 30),
            QualityDrop::Thermalright => (5, min),
        };
        let floor = if quality > pause { pause.max(min) } else { min };
        Some(quality.saturating_sub(step).max(floor))
    }
}

/// Encodes at the requested quality, then lower and lower until the result fits.
///
/// The first attempts are those of the C# drivers. Where the C# would send an
/// oversized picture, which wedges some panels, this goes on down and finally
/// returns [`JpegError::TooLarge`].
pub fn encode_within(
    encoder: &dyn JpegEncoder,
    frame: &Frame,
    mut settings: JpegSettings,
    limit: ByteLimit,
) -> Result<EncodedJpeg, JpegError> {
    settings.quality = settings.quality.clamp(1, 100);
    loop {
        let data = encoder.encode(frame, settings)?;
        let (size, quality) = (data.len(), settings.quality);
        if size <= limit.max_bytes {
            return Ok(EncodedJpeg { data, quality });
        }
        let max_bytes = limit.max_bytes;
        settings.quality = limit.lower(quality).ok_or(JpegError::TooLarge {
            max_bytes,
            size,
            quality,
        })?;
    }
}
