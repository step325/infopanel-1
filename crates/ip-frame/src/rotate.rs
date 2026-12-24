//! Quarter turns.

use crate::{Frame, FrameError, PixelFormat};

/// Clockwise rotation, as the panel settings of InfoPanel define it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Rotation {
    /// As rendered.
    #[default]
    None,
    /// A quarter turn clockwise.
    Deg90,
    /// Half a turn.
    Deg180,
    /// Three quarters clockwise.
    Deg270,
}

impl Rotation {
    /// Whether width and height are exchanged.
    pub const fn swaps_sides(self) -> bool {
        matches!(self, Self::Deg90 | Self::Deg270)
    }
}

impl Frame {
    /// A turned copy. No scaling: fitting the picture to the panel, together with
    /// the rotation chosen for it, belongs to the renderer (see PIANO.md).
    pub fn rotated(&self, rotation: Rotation) -> Result<Self, FrameError> {
        if self.format() == PixelFormat::Uyvy {
            return Err(FrameError::Unsupported(PixelFormat::Uyvy));
        }
        let (width, height) = (self.width() as usize, self.height() as usize);
        let (out_width, out_height) = match rotation.swaps_sides() {
            true => (self.height(), self.width()),
            false => (self.width(), self.height()),
        };
        let size = self.format().bytes_per_pixel();
        let mut data = Vec::with_capacity(self.data().len());
        for y in 0..out_height as usize {
            for x in 0..out_width as usize {
                let (from_x, from_y) = match rotation {
                    Rotation::None => (x, y),
                    Rotation::Deg90 => (y, height - 1 - x),
                    Rotation::Deg180 => (width - 1 - x, height - 1 - y),
                    Rotation::Deg270 => (width - 1 - y, x),
                };
                let start = (from_y * width + from_x) * size;
                data.extend_from_slice(&self.data()[start..start + size]);
            }
        }
        let out = Self::derived(out_width, out_height, self.format(), data);
        Ok(out.with_alpha(self.alpha()))
    }
}
