//! The JPEG of one frame: dimmed, then under the limit of the panel
//! (`JDT:217-277`). The limit is a hard one here.

use ip_frame::{ByteLimit, Dimming, Frame, JpegSettings, QualityDrop, encode_within};

use crate::prepared::Recipe;
use crate::{PanelError, SharedEncoder};

/// The settings that change the bytes of a frame.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Look {
    pub brightness: u8,
    pub quality: u8,
}

pub(super) struct Picture {
    pub encoder: SharedEncoder,
    pub limit: usize,
}

impl Recipe for Picture {
    type Look = Look;

    fn make(&self, frame: &Frame, look: Look) -> Result<Vec<u8>, PanelError> {
        let mut dimmed = frame.clone();
        dimmed.dim(Dimming::ColorMatrix, look.brightness)?;
        let settings = JpegSettings::new(look.quality);
        let limit = ByteLimit::new(self.limit, QualityDrop::Jonsbo);
        let fitted = encode_within(self.encoder.as_ref(), &dimmed, settings, limit)?;
        Ok(fitted.data)
    }
}
