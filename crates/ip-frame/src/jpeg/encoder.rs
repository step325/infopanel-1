//! Encoding with the `jpeg-encoder` crate.

use jpeg_encoder::{ColorType, Encoder, SamplingFactor};

use super::{ChromaSubsampling, JpegEncoder, JpegError, JpegSettings};
use crate::{Frame, PixelFormat};

/// Baseline JPEG written in Rust. Its bytes differ from those of Skia.
#[derive(Debug, Clone, Copy, Default)]
pub struct RustJpegEncoder;

impl JpegEncoder for RustJpegEncoder {
    fn encode(&self, frame: &Frame, settings: JpegSettings) -> Result<Vec<u8>, JpegError> {
        let color = match frame.format() {
            PixelFormat::Rgba8888 => ColorType::Rgba,
            PixelFormat::Bgra8888 => ColorType::Bgra,
            PixelFormat::Rgb888 => ColorType::Rgb,
            PixelFormat::Bgr888 => ColorType::Bgr,
            other => return Err(JpegError::Unsupported(other)),
        };
        let (width, height) = (frame.width(), frame.height());
        let side =
            |value: u32| u16::try_from(value).map_err(|_| JpegError::Dimensions { width, height });
        let sampling = match settings.subsampling {
            ChromaSubsampling::Cs420 => SamplingFactor::F_2_2,
            ChromaSubsampling::Cs422 => SamplingFactor::F_2_1,
            ChromaSubsampling::Cs444 => SamplingFactor::F_1_1,
        };
        let mut out = Vec::new();
        let mut encoder = Encoder::new(&mut out, settings.quality.clamp(1, 100));
        encoder.set_sampling_factor(sampling);
        encoder
            .encode(frame.data(), side(width)?, side(height)?, color)
            .map_err(|error| JpegError::Encoder(error.to_string()))?;
        Ok(out)
    }
}
