//! The JPEG of the frames, under the limit of the screen.

use ip_frame::{ByteLimit, Frame, JpegSettings, QualityDrop, encode_within};

use crate::prepared::{Prepared, Recipe};
use crate::{PanelError, SharedEncoder};

pub(super) struct Jpeg {
    pub encoder: SharedEncoder,
    pub limit: Option<usize>,
}

/// Encodes at the saved quality, lower and lower while the limit is exceeded.
impl Recipe for Jpeg {
    type Look = u8;

    fn make(&self, frame: &Frame, quality: u8) -> Result<Vec<u8>, PanelError> {
        let settings = JpegSettings::new(quality);
        let Some(max_bytes) = self.limit else {
            return Ok(self.encoder.encode(frame, settings)?);
        };
        let limit = ByteLimit::new(max_bytes, QualityDrop::Jonsbo);
        let fitted = encode_within(self.encoder.as_ref(), frame, settings, limit)?;
        Ok(fitted.data)
    }
}

/// The pictures of one open screen.
pub(super) type Pictures = Prepared<Jpeg>;
