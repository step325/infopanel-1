//! The bytes of one frame: brightness, mask, then JPEG under the limit of the
//! panels or RGB565 (`TDT:144-266`). The picture comes already fitted and
//! turned from the renderer.

use std::sync::Arc;

use ip_frame::{
    ByteLimit, Dimming, Frame, JpegSettings, PixelFormat, QualityDrop, Rect, Rotation,
    encode_within,
};

use super::Pixels;
use crate::prepared::Recipe;
use crate::{PanelError, SharedEncoder};

/// The largest JPEG ever sent: past the buffer of its firmware a Trofeo shows
/// one picture and then stays black until plugged in again. The C# caps only
/// the Trofeo, and only down to quality 50; this is a hard limit for both.
pub const MAX_JPEG_BYTES: usize = 400_000;

/// The limit of the LY and LY1 panels (`TDT:1129`, `:1369`): a hard one here,
/// where the C# sends a larger picture at quality 50.
pub const MAX_LY_JPEG_BYTES: usize = 230_000;

/// The pictures drawn over the frames to hide the camera hole of the 6.67"
/// panels, premultiplied, one for each rotation: none, 90, 180 and 270 degrees
/// (`Resources/Overlays/`, decoded by the application).
#[derive(Debug, Clone)]
pub struct MaskOverlays(pub [Arc<Frame>; 4]);

/// The same pictures, not pictures alike: enough to tell a change of choice.
impl PartialEq for MaskOverlays {
    fn eq(&self, other: &Self) -> bool {
        let mut pairs = self.0.iter().zip(&other.0);
        pairs.all(|(mine, theirs)| Arc::ptr_eq(mine, theirs))
    }
}

/// The settings that change the bytes of a frame.
#[derive(Clone, PartialEq)]
pub(super) struct Look {
    pub brightness: u8,
    pub quality: u8,
    pub rotation: Rotation,
    pub mask: Option<MaskOverlays>,
    pub flicker_fix: bool,
}

pub(super) struct Picture {
    pub encoder: SharedEncoder,
    pub pixels: Pixels,
    /// The camera of the Levita is on the other side.
    pub half_turned: bool,
    /// Limit of the JPEG.
    pub limit: usize,
    /// Rows kept when the flicker fix is on; the rest is cut from the bottom.
    pub crop: Option<u32>,
}

impl Picture {
    fn jpeg(&self, mut frame: Frame, look: &Look) -> Result<Vec<u8>, PanelError> {
        // The overlays are those of the C#, drawn at the top left corner. They
        // are 1600x720 at 0 and 180 degrees and 720x1600 at 90 and 270, while
        // the picture stays 1600x720: turned, they cover only part of an edge,
        // and at 180 the other side of a hole that does not move. It looks like
        // a defect, which only a panel can tell; it is reproduced as it is.
        if let Some(MaskOverlays(overlays)) = &look.mask {
            let turns = match look.rotation {
                Rotation::None => 0,
                Rotation::Deg90 => 1,
                Rotation::Deg180 => 2,
                Rotation::Deg270 => 3,
            };
            let turns = (turns + 2 * usize::from(self.half_turned)) % 4;
            frame.overlay(&overlays[turns])?;
        }
        let cut = self.crop.filter(|_| look.flicker_fix);
        if let Some(rows) = cut.filter(|&rows| rows < frame.height()) {
            frame = frame.crop(Rect::new(0, 0, frame.width(), rows))?;
        }
        let settings = JpegSettings::new(look.quality);
        let limit = ByteLimit::new(self.limit, QualityDrop::Thermalright);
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
            Pixels::Jpeg => return self.jpeg(dimmed, &look),
            Pixels::Rgb565 => PixelFormat::Rgb565Le,
            Pixels::Rgb565BigEndian => PixelFormat::Rgb565Be,
        };
        Ok(dimmed.convert(format)?.into_data())
    }
}
