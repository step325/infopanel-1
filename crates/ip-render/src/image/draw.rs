//! `DrawImage` and the layer over an image (`FillRectangle`).

use skia_safe::{
    Canvas, Color, FilterMode, Image, MipmapMode, Paint, Point, Rect, SamplingOptions,
};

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
        let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::Nearest);
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        canvas.draw_image_rect_with_sampling_options(image, None, place.rect(), sampling, &paint);
    });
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
