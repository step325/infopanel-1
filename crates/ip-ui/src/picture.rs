//! Frames made by the program, as textures of the interface.

use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

use eframe::egui::{
    Align2, Color32, ColorImage, Context, Rect, TextureHandle, TextureOptions, Ui, Vec2, pos2,
};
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

/// The largest rectangle with the shape of `picture` in the middle of `area`.
fn fitted(area: Rect, picture: Vec2) -> Rect {
    let scale = (area.width() / picture.x).min(area.height() / picture.y);
    Align2::CENTER_CENTER.align_size_within_rect(picture * scale, area)
}

/// Draws a texture as large as it fits in `area`, keeping its shape.
pub(crate) fn paint(ui: &Ui, area: Rect, texture: &TextureHandle) {
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let place = fitted(area, texture.resolution_vec2());
    ui.painter()
        .image(texture.id(), place, whole, Color32::WHITE);
}

/// The textures of pictures the program makes, made again only when a frame changes.
pub(crate) struct Pictures<K = Guid>(HashMap<K, (u64, TextureHandle)>);

impl<K> Default for Pictures<K> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<K: Clone + Eq + Hash + Debug> Pictures<K> {
    pub(crate) fn texture(
        &mut self,
        ctx: &Context,
        of: &K,
        frame: &Frame,
    ) -> Option<&TextureHandle> {
        let fresh = |(version, _): &(u64, TextureHandle)| *version == frame.version();
        if !self.0.get(of).is_some_and(fresh) {
            // The graphics card refuses larger textures.
            let limit = ctx.input(|input| input.max_texture_side);
            let side = frame.width().max(frame.height()) as usize;
            let image = color_image(frame).filter(|_| side <= limit)?;
            let name = format!("picture {of:?}");
            let texture = ctx.load_texture(name, image, TextureOptions::LINEAR);
            self.0.insert(of.clone(), (frame.version(), texture));
        }
        self.0.get(of).map(|(_, texture)| texture)
    }

    /// Frees the textures of the pictures the program no longer holds.
    pub(crate) fn keep<V>(&mut self, held: &HashMap<K, V>) {
        self.0.retain(|of, _| held.contains_key(of));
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
