//! Reading the color of each pixel, as `SKBitmap.GetPixel` returns it.

use crate::{AlphaType, Frame, FrameError};

/// Skia's rounding when it undoes premultiplication.
fn unpremultiply(value: u8, alpha: u8) -> u8 {
    if alpha == 0 {
        return 0;
    }
    let alpha = u64::from(alpha);
    let scale = ((255 << 24) + alpha / 2) / alpha;
    let color = (scale * u64::from(value) + (1 << 23)) >> 24;
    u8::try_from(color).unwrap_or(u8::MAX)
}

impl Frame {
    /// Red, green and blue of every pixel, row by row, not premultiplied.
    pub(crate) fn colors(&self) -> Result<impl Iterator<Item = [u8; 3]> + '_, FrameError> {
        let format = self.format();
        let (red, blue) = format
            .red_and_blue()
            .ok_or(FrameError::Unsupported(format))?;
        let premultiplied = self.alpha() == AlphaType::Premultiplied;
        let pixels = self.data().chunks_exact(format.bytes_per_pixel());
        Ok(pixels.map(move |pixel| {
            let color = [pixel[red], pixel[1], pixel[blue]];
            match pixel.get(3) {
                Some(&alpha) if premultiplied => color.map(|v| unpremultiply(v, alpha)),
                _ => color,
            }
        }))
    }
}
