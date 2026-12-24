//! The paints of `SkiaGraphics`, all antialiased.

use skia_safe::{Canvas, Color, Paint, PaintStyle, Path, Rect};

use crate::color::parse_color;

/// A paint with nothing but antialiasing.
pub(super) fn smooth() -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint
}

/// Fills with a color.
pub(super) fn fill(color: Color) -> Paint {
    let mut paint = smooth();
    paint.set_color(color);
    paint
}

/// Draws the outline with a color and a width.
pub(super) fn stroke(color: Color, width: i32) -> Paint {
    let mut paint = fill(color);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(width as f32);
    paint
}

/// `SKColor.TryParse`, for the parts the C# leaves out when the color is none.
pub(super) fn optional(text: &str) -> Option<Color> {
    parse_color(text).map(Color::new)
}

/// The frame of a chart: one pixel wide, on whole pixels.
pub(super) fn frame(canvas: &Canvas, path: &Path, color: &str) {
    if let Some(color) = optional(color) {
        canvas.draw_path(path, &stroke(color, 1));
    }
}

/// The box of a chart half a pixel in, where the frame goes.
pub(super) fn frame_box(width: i32, height: i32) -> Rect {
    Rect::new(0.5, 0.5, width as f32 - 0.5, height as f32 - 0.5)
}
