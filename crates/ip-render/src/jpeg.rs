//! JPEG with Skia, as the panel tasks of the C# program write it: baseline, one scan,
//! Huffman tables optimized for the picture, alpha ignored.

use ip_frame::{ChromaSubsampling, Frame, JpegEncoder, JpegError, JpegSettings, PixelFormat};
use skia_safe::jpeg_encoder::{Downsample, Options, encode_pixmap};
use skia_safe::{AlphaType, ColorType, ImageInfo, Pixmap};

/// The encoder the program hands to the panel drivers. It keeps nothing, so any thread
/// may use it.
#[derive(Debug, Clone, Copy, Default)]
pub struct SkiaJpegEncoder;

/// The pixels with four bytes each, which Skia reads, and their order.
fn four_bytes(frame: &Frame) -> Result<(Vec<u8>, ColorType), JpegError> {
    let color = match frame.format() {
        PixelFormat::Rgba8888 => return Ok((frame.data().to_vec(), ColorType::RGBA8888)),
        PixelFormat::Bgra8888 => return Ok((frame.data().to_vec(), ColorType::BGRA8888)),
        PixelFormat::Rgb888 => ColorType::RGBA8888,
        PixelFormat::Bgr888 => ColorType::BGRA8888,
        other => return Err(JpegError::Unsupported(other)),
    };
    let pixels = frame.data().as_chunks::<3>().0.iter();
    let data = pixels.flat_map(|&[a, b, c]| [a, b, c, 255]).collect();
    Ok((data, color))
}

impl JpegEncoder for SkiaJpegEncoder {
    fn encode(&self, frame: &Frame, settings: JpegSettings) -> Result<Vec<u8>, JpegError> {
        let (mut data, color) = four_bytes(frame)?;
        let (width, height) = (frame.width(), frame.height());
        let too_large = JpegError::Dimensions { width, height };
        if width > u32::from(u16::MAX) || height > u32::from(u16::MAX) {
            return Err(too_large);
        }
        let size = (width as i32, height as i32);
        let info = ImageInfo::new(size, color, AlphaType::Premul, None);
        let failed = || JpegError::Encoder("Skia did not encode the picture".to_owned());
        let pixels = Pixmap::new(&info, &mut data, width as usize * 4).ok_or_else(failed)?;
        let options = Options {
            quality: u32::from(settings.quality.clamp(1, 100)),
            downsample: match settings.subsampling {
                ChromaSubsampling::Cs420 => Downsample::BothDirections,
                ChromaSubsampling::Cs422 => Downsample::Horizontal,
                ChromaSubsampling::Cs444 => Downsample::No,
            },
            ..Options::default()
        };
        let encoded = encode_pixmap(&pixels, &options).ok_or_else(failed)?;
        Ok(encoded.as_bytes().to_vec())
    }
}
