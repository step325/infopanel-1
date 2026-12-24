//! What stands for an image on its way (`CreateMaterialNoImageBitmap`): a pale card with
//! a small picture in a circle.

use skia_safe::{Color, Image, Paint, PaintStyle, PathBuilder, Rect};

use crate::RenderError;
use crate::surface::Surface;

fn paint(color: (u8, u8, u8), smooth: bool) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(smooth);
    paint.set_color(Color::from_rgb(color.0, color.1, color.2));
    paint
}

const EDGE: (u8, u8, u8) = (158, 158, 158);

pub(crate) fn placeholder(width: i32, height: i32) -> Result<Image, RenderError> {
    let mut surface = Surface::new(width, height)?;
    let canvas = surface.canvas();
    canvas.clear(Color::from_rgb(250, 250, 250));
    let mut border = paint(EDGE, false);
    border.set_style(PaintStyle::Stroke);
    border.set_stroke_width(1.0);
    let inner = Rect::from_wh((width - 1) as f32, (height - 1) as f32);
    canvas.draw_rect(inner, &border);
    let centre = (width as f32 / 2.0, height as f32 / 2.0);
    let radius = width.min(height) as f32 * 0.15;
    canvas.draw_circle(centre, radius, &paint((224, 224, 224), true));
    let mut icon = paint(EDGE, true);
    icon.set_stroke_width(2.0);
    icon.set_style(PaintStyle::Stroke);
    let size = radius * 0.6;
    let (left, top) = (centre.0 - size / 2.0, centre.1 - size / 2.0);
    canvas.draw_rect(Rect::from_xywh(left, top, size, size), &icon);
    let at = |x: f32, y: f32| (left + size * x, top + size * y);
    let mut peaks = PathBuilder::new();
    peaks.move_to(at(0.2, 0.8));
    peaks.line_to(at(0.4, 0.5));
    peaks.line_to(at(0.6, 0.7));
    peaks.line_to(at(0.8, 0.4));
    canvas.draw_path(&peaks.detach(), &icon);
    icon.set_style(PaintStyle::Fill);
    canvas.draw_circle(at(0.75, 0.25), size * 0.08, &icon);
    Ok(surface.image())
}
