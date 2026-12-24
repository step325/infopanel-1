//! An image of a plugin, copied at every frame.

use skia_safe::{
    AlphaType, ColorType, CubicResampler, Data, Image, ImageInfo, Paint, Rect, images,
};

use super::{PluginFrame, PluginImageSource};
use crate::RenderError;
use crate::surface::Surface;

/// The size the plugin declares and, when there is one, its picture.
pub(crate) type Copied = ((i32, i32), Option<Image>);

fn size(width: u32, height: u32) -> (i32, i32) {
    let side = |value: u32| i32::try_from(value).unwrap_or(0);
    (side(width), side(height))
}

/// `None` for an image no plugin publishes.
pub(crate) fn copy(
    source: &dyn PluginImageSource,
    plugin: &str,
    image: &str,
    pixels: &mut Vec<u8>,
) -> Result<Option<Copied>, RenderError> {
    match source.frame(plugin, image, pixels) {
        PluginFrame::Unknown => Ok(None),
        PluginFrame::Nothing { width, height } => Ok(Some((size(width, height), None))),
        PluginFrame::Picture { width, height } => {
            let error = RenderError::Picture("copy");
            if u64::from(width) * u64::from(height) * 4 != pixels.len() as u64 {
                return Err(error);
            }
            let dimensions = size(width, height);
            let info = ImageInfo::new(dimensions, ColorType::RGBA8888, AlphaType::Premul, None);
            let row = width as usize * 4;
            let picture = images::raster_from_data(&info, Data::new_copy(pixels), row);
            Ok(Some((dimensions, Some(picture.ok_or(error)?))))
        }
    }
}

/// The picture at the size it is drawn at: itself when it already is, else resized with
/// the Mitchell filter.
pub(crate) fn resized(image: Image, size: (i32, i32)) -> Result<Image, RenderError> {
    if (image.width(), image.height()) == size {
        return Ok(image);
    }
    let mut surface = Surface::new(size.0, size.1)?;
    let target = Rect::from_wh(size.0 as f32, size.1 as f32);
    surface.canvas().draw_image_rect_with_sampling_options(
        image,
        None,
        target,
        CubicResampler::mitchell(),
        &Paint::default(),
    );
    Ok(surface.image())
}
