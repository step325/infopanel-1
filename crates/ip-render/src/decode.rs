//! A picture file read into a frame, for those the program itself carries.

use ip_frame::{AlphaType, Frame, PixelFormat};
use skia_safe::image::CachingHint;
use skia_safe::{ColorType, Data, Image, ImageInfo};

use crate::RenderError;

/// Decodes a picture, such as a PNG, into premultiplied RGBA, as `SKBitmap.Decode`
/// gives it to `ApplyDisplayMask`. Meant for the files of the program: those of a
/// profile go through the renderer, which limits their size.
pub fn decode_picture(bytes: &[u8]) -> Result<Frame, RenderError> {
    let failed = || RenderError::Picture("decode");
    let image = Image::from_encoded(Data::new_copy(bytes)).ok_or_else(failed)?;
    let (width, height) = (image.width(), image.height());
    let size = |side: i32| u32::try_from(side).map_err(|_| failed());
    let (wide, high) = (size(width)?, size(height)?);
    let stride = wide as usize * 4;
    let mut data = vec![0; stride * high as usize];
    let info = ImageInfo::new(
        (width, height),
        ColorType::RGBA8888,
        skia_safe::AlphaType::Premul,
        None,
    );
    let read = image.read_pixels(&info, &mut data, stride, (0, 0), CachingHint::Disallow);
    if !read {
        return Err(failed());
    }
    let format = PixelFormat::Rgba8888;
    Ok(Frame::new(
        wide,
        high,
        format,
        AlphaType::Premultiplied,
        data,
    )?)
}
