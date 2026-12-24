//! Drawing a picture with transparency over an opaque frame.

use crate::{AlphaType, Frame, FrameError, PixelFormat};

/// What stays of a value under a source of the given alpha, rounded as Skia does.
fn below(value: u8, alpha: u8) -> u8 {
    // At most (255 * 255 + 255) >> 8, which is 255.
    ((u16::from(value) * u16::from(255 - alpha) + 255) >> 8) as u8
}

impl Frame {
    /// Draws `top` over this frame from the top left corner, cut at the edges
    /// ("source over"), as the display mask of the Thermalright panels is drawn.
    ///
    /// This frame must be opaque with one byte per color channel, `top` BGRA or
    /// RGBA with premultiplied alpha. The rounding is the one of Skia over an
    /// RGBA picture, the case of the C# driver; Skia rounds differently when
    /// both pictures are BGRA, and that is not reproduced.
    pub fn overlay(&mut self, top: &Frame) -> Result<(), FrameError> {
        let format = self.format();
        let (red, blue) = format
            .red_and_blue()
            .ok_or(FrameError::Unsupported(format))?;
        if self.alpha() != AlphaType::Opaque {
            return Err(FrameError::NotOpaque);
        }
        let (top_red, top_blue) = match top.format() {
            PixelFormat::Rgba8888 => (0, 2),
            PixelFormat::Bgra8888 => (2, 0),
            other => return Err(FrameError::Unsupported(other)),
        };
        if top.alpha() != AlphaType::Premultiplied {
            return Err(FrameError::NotPremultiplied);
        }
        let (size, stride) = (format.bytes_per_pixel(), self.stride());
        let rows = self.data_mut().chunks_exact_mut(stride);
        for (row, source) in rows.zip(top.data().chunks_exact(top.stride())) {
            let pixels = row.chunks_exact_mut(size);
            for (pixel, source) in pixels.zip(source.as_chunks::<4>().0) {
                for (to, from) in [(red, top_red), (1, 1), (blue, top_blue)] {
                    // Saturating: a color above its alpha is not premultiplied.
                    pixel[to] = below(pixel[to], source[3]).saturating_add(source[from]);
                }
            }
        }
        Ok(())
    }
}
