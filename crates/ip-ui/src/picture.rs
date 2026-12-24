//! Frames made by the program, as textures of the interface.

use std::collections::HashMap;

use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions};
use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_model::Guid;

/// The picture `egui` draws for a frame; none for a format that cannot be converted.
pub(crate) fn color_image(frame: &Frame) -> Option<ColorImage> {
    let size = [frame.width() as usize, frame.height() as usize];
    let premultiplied = frame.alpha() == AlphaType::Premultiplied;
    match frame.format() {
        PixelFormat::Rgba8888 if premultiplied => {
            Some(ColorImage::from_rgba_premultiplied(size, frame.data()))
        }
        PixelFormat::Bgra8888 if premultiplied => {
            let mut data = frame.data().to_vec();
            let (pixels, _) = data.as_chunks_mut::<4>();
            pixels.iter_mut().for_each(|pixel| pixel.swap(0, 2));
            Some(ColorImage::from_rgba_premultiplied(size, &data))
        }
        _ => {
            let opaque = frame.convert(PixelFormat::Rgb888).ok()?;
            Some(ColorImage::from_rgb(size, opaque.data()))
        }
    }
}

/// The textures of the previews, made again only when a frame changes.
#[derive(Default)]
pub(crate) struct Pictures(HashMap<Guid, (u64, TextureHandle)>);

impl Pictures {
    pub(crate) fn texture(
        &mut self,
        ctx: &Context,
        guid: Guid,
        frame: &Frame,
    ) -> Option<&TextureHandle> {
        let fresh = |(version, _): &(u64, TextureHandle)| *version == frame.version();
        if !self.0.get(&guid).is_some_and(fresh) {
            // The graphics card refuses larger textures.
            let limit = ctx.input(|input| input.max_texture_side);
            let side = frame.width().max(frame.height()) as usize;
            let image = color_image(frame).filter(|_| side <= limit)?;
            let name = format!("preview {guid}");
            let texture = ctx.load_texture(name, image, TextureOptions::LINEAR);
            self.0.insert(guid, (frame.version(), texture));
        }
        self.0.get(&guid).map(|(_, texture)| texture)
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Color32;
    use ip_frame::{AlphaType, Frame, PixelFormat};

    use super::color_image;

    fn one(format: PixelFormat, alpha: AlphaType, data: &[u8]) -> Color32 {
        let frame = Frame::new(1, 1, format, alpha, data.to_vec()).unwrap();
        color_image(&frame).unwrap().pixels()[0]
    }

    #[test]
    fn the_channels_come_out_in_their_places() {
        let red = Color32::from_rgb(255, 0, 0);
        let opaque = AlphaType::Opaque;
        assert_eq!(one(PixelFormat::Bgra8888, opaque, &[0, 0, 255, 0]), red);
        assert_eq!(one(PixelFormat::Rgba8888, opaque, &[255, 0, 0, 0]), red);
        assert_eq!(one(PixelFormat::Bgr888, opaque, &[0, 0, 255]), red);
    }

    #[test]
    fn premultiplied_pixels_keep_their_transparency() {
        let half = Color32::from_rgba_premultiplied(64, 0, 0, 128);
        let alpha = AlphaType::Premultiplied;
        assert_eq!(one(PixelFormat::Bgra8888, alpha, &[0, 0, 64, 128]), half);
        assert_eq!(one(PixelFormat::Rgba8888, alpha, &[64, 0, 0, 128]), half);
    }
}
