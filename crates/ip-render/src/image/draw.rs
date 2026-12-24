//! `DrawImage`, `CanvasExtensions.DrawPicture` for what the helper has drawn of an SVG,
//! and the layer over an image (`FillRectangle`).

use skia_safe::{
    Canvas, Color, FilterMode, Image, MipmapMode, Paint, Point, Rect, SamplingOptions,
};

use super::vector::Rendition;
use crate::placement::{center, mirror, rotate, with_opacity};

/// Where and how a picture goes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Placement {
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) rotation: i32,
    pub(crate) flip_x: bool,
    pub(crate) opacity: f32,
}

impl Placement {
    fn centre(&self) -> (i32, i32) {
        center(self.x, self.y, self.width, self.height)
    }

    fn rect(&self) -> Rect {
        let (x, y) = (self.x as f32, self.y as f32);
        Rect::from_xywh(x, y, self.width as f32, self.height as f32)
    }
}

/// Stretched into the box, linear with the nearest mipmap. The mirror comes before the
/// turn, so a mirrored picture turns the other way round.
pub(crate) fn picture(canvas: &Canvas, image: &Image, place: &Placement) {
    canvas.save();
    with_opacity(canvas, place.opacity, || {
        let middle = place.centre();
        if place.flip_x {
            mirror(canvas, Point::new(middle.0 as f32, middle.1 as f32));
        }
        rotate(canvas, place.rotation, middle);
        stretched(canvas, image, place.rect());
    });
    canvas.restore();
}

pub(crate) fn stretched(canvas: &Canvas, image: &Image, target: Rect) {
    let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::Nearest);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    canvas.draw_image_rect_with_sampling_options(image, None, target, sampling, &paint);
}

/// An SVG, stretched into the box, with what leaves the box around it. The mirror is
/// about the middle of the box; the centre of the turn takes half the *width* for the
/// height too, as the C# does, so a picture that is not square moves when turned.
/// Opacity is ignored there, so it is not asked here.
pub(crate) fn svg(canvas: &Canvas, rendition: &Rendition, place: &Placement) {
    let Some(image) = &rendition.image else {
        return;
    };
    let (x, y) = (place.x as f32, place.y as f32);
    let (width, height) = (place.width as f32, place.height as f32);
    let (across, down) = rendition.size;
    let scale = (width / across as f32, height / down as f32);
    let [left, top, ..] = rendition.margins.map(|margin| margin as f32);
    let target = Rect::from_xywh(
        x - left * scale.0,
        y - top * scale.1,
        image.width() as f32 * scale.0,
        image.height() as f32 * scale.1,
    );
    canvas.save();
    if place.flip_x {
        mirror(canvas, Point::new(x + width / 2.0, y + height / 2.0));
    }
    let half = width / 2.0;
    rotate(
        canvas,
        place.rotation,
        ((x + half) as i32, (y + half) as i32),
    );
    stretched(canvas, image, target);
    canvas.restore();
}

/// A rectangle of one color over the picture, turned with it.
pub(crate) fn layer(canvas: &Canvas, color: Color, place: &Placement) {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color);
    canvas.save();
    rotate(canvas, place.rotation, place.centre());
    canvas.draw_rect(place.rect(), &paint);
    canvas.restore();
}
