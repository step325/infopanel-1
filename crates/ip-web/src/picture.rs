//! A frame as the bytes of a picture file.

use ip_frame::{AlphaType, Frame, JpegEncoder, JpegError, JpegSettings, PixelFormat};

use crate::route::ImageFormat;

/// The original offers PNG only, so there is no value to copy.
const JPEG_QUALITY: u8 = 90;

#[derive(Debug, thiserror::Error)]
pub(crate) enum PictureError {
    #[error("cannot show {0:?} frames")]
    Unsupported(PixelFormat),
    #[error(transparent)]
    Png(#[from] png::EncodingError),
    #[error(transparent)]
    Jpeg(#[from] JpegError),
}

pub(crate) fn encode(
    frame: &Frame,
    format: ImageFormat,
    jpeg: &dyn JpegEncoder,
) -> Result<Vec<u8>, PictureError> {
    match format {
        ImageFormat::Png => png_file(frame),
        ImageFormat::Jpeg => Ok(jpeg.encode(frame, JpegSettings::new(JPEG_QUALITY))?),
    }
}

/// PNG stores colors not multiplied by alpha. This is the single precision
/// arithmetic of skcms, which Skia uses for the original: it gives the observed byte
/// for every color and alpha, where an exact division misses 161 of them.
fn straight(color: u8, alpha: u8) -> u8 {
    if alpha == 0 {
        return 0;
    }
    const UNIT: f32 = 1.0 / 255.0;
    let scale = 1.0 / (f32::from(alpha) * UNIT);
    // A float cast to u8 saturates, as a color above its alpha needs.
    (f32::from(color) * UNIT * scale * 255.0 + 0.5) as u8
}

/// The pixels as RGBA when the frame has a meaningful alpha, else as RGB: the two
/// layouts Skia chooses for the original.
fn pixels(frame: &Frame) -> Result<(png::ColorType, Vec<u8>), PictureError> {
    let (red, blue) = match frame.format() {
        PixelFormat::Rgba8888 | PixelFormat::Rgb888 => (0, 2),
        PixelFormat::Bgra8888 | PixelFormat::Bgr888 => (2, 0),
        other => return Err(PictureError::Unsupported(other)),
    };
    let step = frame.format().bytes_per_pixel();
    let source = frame.data().chunks_exact(step);
    if step == 4 && frame.alpha() == AlphaType::Premultiplied {
        let data = source.flat_map(|p| {
            let alpha = p[3];
            let color = |at: usize| straight(p[at], alpha);
            [color(red), color(1), color(blue), alpha]
        });
        return Ok((png::ColorType::Rgba, data.collect()));
    }
    let data = source.flat_map(|p| [p[red], p[1], p[blue]]);
    Ok((png::ColorType::Rgb, data.collect()))
}

/// Compressed lightly: a picture is made many times a second.
fn png_file(frame: &Frame) -> Result<Vec<u8>, PictureError> {
    let (color, data) = pixels(frame)?;
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, frame.width(), frame.height());
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&data)?;
    writer.finish()?;
    Ok(file)
}
