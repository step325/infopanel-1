//! Conversions to the formats the panels take.

use crate::{Frame, FrameError, PixelFormat, uyvy};

/// How 8 bit channels are reduced to 5 and 6 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quantize {
    /// Drop the low bits: TRCC, the Thermalright driver and the serial library.
    Truncate,
    /// Round to nearest: what Skia does when it draws on an RGB565 surface,
    /// which is how the BeadaPanel picture is produced.
    Nearest,
}

fn pack_565([r, g, b]: [u8; 3], quantize: Quantize) -> u16 {
    let reduce = |value: u8, max: u16| match quantize {
        Quantize::Truncate => u16::from(value) * (max + 1) / 256,
        Quantize::Nearest => (u16::from(value) * max + 127) / 255,
    };
    reduce(r, 31) << 11 | reduce(g, 63) << 5 | reduce(b, 31)
}

fn pack(colors: impl Iterator<Item = [u8; 3]>, format: PixelFormat, quantize: Quantize) -> Vec<u8> {
    let pixel = |color| pack_565(color, quantize);
    match format {
        PixelFormat::Rgba8888 => colors.flat_map(|[r, g, b]| [r, g, b, 255]).collect(),
        PixelFormat::Bgra8888 => colors.flat_map(|[r, g, b]| [b, g, r, 255]).collect(),
        PixelFormat::Rgb888 => colors.flatten().collect(),
        PixelFormat::Bgr888 => colors.flat_map(|[r, g, b]| [b, g, r]).collect(),
        PixelFormat::Rgb565Le => colors.flat_map(|c| pixel(c).to_le_bytes()).collect(),
        PixelFormat::Rgb565Be => colors.flat_map(|c| pixel(c).to_be_bytes()).collect(),
        PixelFormat::Uyvy => uyvy::pack(colors),
    }
}

impl Frame {
    /// The same picture in another format, truncating for RGB565.
    ///
    /// The result is opaque, with alpha 255 where the format has it, and
    /// premultiplied colors are divided by alpha first. Frames in RGB565 or
    /// UYVY can only be "converted" to their own format.
    pub fn convert(&self, format: PixelFormat) -> Result<Self, FrameError> {
        self.convert_quantized(format, Quantize::Truncate)
    }

    /// Like [`Frame::convert`], choosing how RGB565 channels are reduced.
    pub fn convert_quantized(
        &self,
        format: PixelFormat,
        quantize: Quantize,
    ) -> Result<Self, FrameError> {
        if format == self.format() && format.red_and_blue().is_none() {
            return Ok(self.clone());
        }
        if format == PixelFormat::Uyvy && !self.width().is_multiple_of(2) {
            return Err(FrameError::OddWidth(self.width()));
        }
        let data = pack(self.colors()?, format, quantize);
        Ok(Self::derived(self.width(), self.height(), format, data))
    }
}
