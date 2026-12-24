//! Where an element goes: position, centre of rotation, opacity and clip.

use skia_safe::{Canvas, Color, Paint, Point, Rect};

/// `(int)Math.Floor(coordinate * scale)`, the product being a `float` as in C#.
pub fn position(coordinate: i32, scale: f32) -> i32 {
    (coordinate as f32 * scale).floor() as i32
}

/// The centre of a box, with the integer division of the C#: an odd side moves the
/// centre by half a pixel.
pub(crate) fn center(x: i32, y: i32, width: i32, height: i32) -> (i32, i32) {
    (x + width / 2, y + height / 2)
}

/// Mirrors about a vertical line through `pivot`.
pub(crate) fn mirror(canvas: &Canvas, pivot: Point) {
    canvas.translate(pivot);
    canvas.scale((-1.0, 1.0));
    canvas.translate(-pivot);
}

/// Turns the canvas around a point, when there is something to turn.
pub(crate) fn rotate(canvas: &Canvas, degrees: i32, around: (i32, i32)) {
    if degrees != 0 {
        let point = Point::new(around.0 as f32, around.1 as f32);
        canvas.rotate(degrees as f32, Some(point));
    }
}

/// Draws through a layer of the given opacity, when it is less than full.
pub(crate) fn with_opacity(canvas: &Canvas, opacity: f32, draw: impl FnOnce()) {
    if opacity >= 1.0 {
        return draw();
    }
    let mut paint = Paint::default();
    // `(byte)(255 * opacity)`: truncated.
    let alpha = (255.0 * opacity.max(0.0)) as u8;
    paint.set_color(Color::from_argb(alpha, 255, 255, 255));
    let layer = skia_safe::canvas::SaveLayerRec::default().paint(&paint);
    canvas.save_layer(&layer);
    draw();
    canvas.restore();
}

/// Draws only inside a rectangle.
pub(crate) fn with_clip(canvas: &Canvas, x: i32, y: i32, size: (i32, i32), draw: impl FnOnce()) {
    let (left, top) = (x as f32, y as f32);
    let (right, bottom) = ((x + size.0) as f32, (y + size.1) as f32);
    canvas.save();
    canvas.clip_rect(Rect::new(left, top, right, bottom), None, None);
    draw();
    canvas.restore();
}

#[cfg(test)]
mod tests {
    use skia_safe::{Color, surfaces};

    use super::{center, with_opacity};

    #[test]
    fn an_odd_side_uses_integer_division() {
        assert_eq!(center(10, 10, 5, 3), (12, 11));
    }

    #[test]
    fn opacity_is_that_of_a_layer_of_truncated_alpha() {
        let mut surface = surfaces::raster_n32_premul((1, 1)).unwrap();
        let canvas = surface.canvas();
        with_opacity(canvas, 0.5, || {
            canvas.clear(Color::WHITE);
        });
        let pixel = surface
            .image_snapshot()
            .peek_pixels()
            .unwrap()
            .get_color((0, 0));
        assert_eq!(pixel.a(), 127);
    }
}
