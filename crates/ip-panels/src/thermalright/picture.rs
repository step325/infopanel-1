//! The bytes of one frame: brightness, mask, then JPEG under the limit of the
//! panels or RGB565 (`TDT:144-266`). The picture comes already fitted and
//! turned from the renderer.

use std::sync::Arc;

use ip_frame::{
    ByteLimit, Dimming, Frame, JpegSettings, PixelFormat, QualityDrop, Rotation, encode_within,
};

use super::Pixels;
use crate::prepared::Recipe;
use crate::{PanelError, SharedEncoder};

/// The largest JPEG ever sent: past the buffer of its firmware a Trofeo shows
/// one picture and then stays black until plugged in again. The C# caps only
/// the Trofeo, and only down to quality 50; this is a hard limit for both.
pub const MAX_JPEG_BYTES: usize = 400_000;

/// The pictures drawn over the frames to hide the camera hole of the 6.67"
/// panels, premultiplied, one for each rotation: none, 90, 180 and 270 degrees
/// (`Resources/Overlays/`, decoded by the application).
#[derive(Debug, Clone)]
pub struct MaskOverlays(pub [Arc<Frame>; 4]);

/// The settings that change the bytes of a frame.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Look {
    pub brightness: u8,
    pub quality: u8,
    pub rotation: Rotation,
}

pub(super) struct Picture {
    pub encoder: SharedEncoder,
    pub pixels: Pixels,
    pub mask: Option<MaskOverlays>,
    /// The camera of the Levita is on the other side.
    pub half_turned: bool,
}

impl Picture {
    fn jpeg(&self, mut frame: Frame, look: Look) -> Result<Vec<u8>, PanelError> {
        if let Some(MaskOverlays(overlays)) = &self.mask {
            let turns = match look.rotation {
                Rotation::None => 0,
                Rotation::Deg90 => 1,
                Rotation::Deg180 => 2,
                Rotation::Deg270 => 3,
            };
            let turns = (turns + 2 * usize::from(self.half_turned)) % 4;
            frame.overlay(&overlays[turns])?;
        }
        let settings = JpegSettings::new(look.quality);
        let limit = ByteLimit::new(MAX_JPEG_BYTES, QualityDrop::Thermalright);
        let fitted = encode_within(self.encoder.as_ref(), &frame, settings, limit)?;
        Ok(fitted.data)
    }
}

impl Recipe for Picture {
    type Look = Look;

    fn make(&self, frame: &Frame, look: Look) -> Result<Vec<u8>, PanelError> {
        let mut dimmed = frame.clone();
        dimmed.dim(Dimming::ColorMatrix, look.brightness)?;
        // Neither mask nor limit on the raw pictures, as in the C#.
        let format = match self.pixels {
            Pixels::Jpeg => return self.jpeg(dimmed, look),
            Pixels::Rgb565 => PixelFormat::Rgb565Le,
            Pixels::Rgb565BigEndian => PixelFormat::Rgb565Be,
        };
        Ok(dimmed.convert(format)?.into_data())
    }
}
