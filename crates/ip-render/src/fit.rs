//! A frame made to the size and rotation of a panel (`EnsureBitmapSize`): one scale for
//! both sides, centred, the rest empty.

use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};
use skia_safe::canvas::SrcRectConstraint;
use skia_safe::{Color, Data, FilterMode, Image, MipmapMode, Paint, Rect, SamplingOptions, images};

use crate::RenderError;
use crate::surface::{Surface, info};

/// Fits a frame of the renderer (premultiplied BGRA) into `width` by `height`, turned
/// clockwise by `rotation`. It is scaled by one factor with a linear filter and no
/// mipmap, and centred. With [`AlphaType::Premultiplied`] the bands around it are
/// transparent; with [`AlphaType::Opaque`] the frame is laid over black, bands included,
/// as the C# does by drawing the profile into an opaque bitmap. A frame that already
/// has the size and is not turned is copied as it is.
pub fn fit_to_panel(
    frame: &Frame,
    width: u32,
    height: u32,
    rotation: Rotation,
    alpha: AlphaType,
) -> Result<Frame, RenderError> {
    if frame.format() != PixelFormat::Bgra8888 {
        return Err(RenderError::Picture("read"));
    }
    let same = (frame.width(), frame.height()) == (width, height);
    let data = if same && rotation == Rotation::None {
        let mut data = frame.data().to_vec();
        if alpha == AlphaType::Opaque {
            let (pixels, _) = data.as_chunks_mut::<4>();
            pixels.iter_mut().for_each(|pixel| pixel[3] = 255);
        }
        data
    } else {
        drawn(frame, width, height, rotation, alpha)?
    };
    let format = PixelFormat::Bgra8888;
    Ok(Frame::new(width, height, format, alpha, data)?)
}

fn picture(frame: &Frame) -> Result<Image, RenderError> {
    let size = (frame.width() as i32, frame.height() as i32);
    let data = Data::new_copy(frame.data());
    let image = images::raster_from_data(&info(size.0, size.1), data, frame.stride());
    image.ok_or(RenderError::Picture("wrap"))
}

fn drawn(
    frame: &Frame,
    width: u32,
    height: u32,
    rotation: Rotation,
    alpha: AlphaType,
) -> Result<Vec<u8>, RenderError> {
    let side = |side: u32| i32::try_from(side).unwrap_or(i32::MAX);
    let target = (side(width), side(height));
    let mut surface = Surface::new(target.0, target.1)?;
    let (own_width, own_height) = (frame.width() as i32, frame.height() as i32);
    let (degrees, turned) = match rotation {
        Rotation::None => (0.0, (own_width, own_height)),
        Rotation::Deg90 => (90.0, (own_height, own_width)),
        Rotation::Deg180 => (180.0, (own_width, own_height)),
        Rotation::Deg270 => (270.0, (own_height, own_width)),
    };
    let scale = (target.0 as f32 / turned.0 as f32).min(target.1 as f32 / turned.1 as f32);
    let scaled = (
        (turned.0 as f32 * scale) as i32,
        (turned.1 as f32 * scale) as i32,
    );
    let (x, y) = ((target.0 - scaled.0) / 2, (target.1 - scaled.1) / 2);
    let image = picture(frame)?;
    let canvas = surface.canvas();
    canvas.clear(match alpha {
        AlphaType::Opaque => Color::BLACK,
        AlphaType::Premultiplied => Color::TRANSPARENT,
    });
    canvas.translate((
        x as f32 + scaled.0 as f32 / 2.0,
        y as f32 + scaled.1 as f32 / 2.0,
    ));
    canvas.rotate(degrees, None);
    canvas.scale((scale, scale));
    canvas.translate((-(own_width as f32) / 2.0, -(own_height as f32) / 2.0));
    let whole = Rect::from_wh(own_width as f32, own_height as f32);
    let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::None);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    let source = Some((&whole, SrcRectConstraint::Fast));
    canvas.draw_image_rect_with_sampling_options(image, source, whole, sampling, &paint);
    Ok(surface.frame()?.data().to_vec())
}
