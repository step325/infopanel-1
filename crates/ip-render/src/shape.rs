//! The shape and guide branches of `PanelDraw`: fill, then frame centred on the outline.
//! A color that is not one leaves its part out; one bad color of the gradient leaves the
//! part in the first color.

mod angle;
mod gradient;
mod path;

use std::f64::consts::PI;

use ip_model::{GuideItem, ShapeItem};
use skia_safe::{Canvas, Color, Matrix, Paint, Point};

use crate::paint::{fill, optional, stroke};
use crate::placement::position;
use crate::scene::Painter;

pub(crate) use angle::ShapeClocks;

/// The two further colors and the angle of the gradient of a shape.
struct Blend {
    colors: [Color; 2],
    angle: i32,
}

fn draw(
    canvas: &Canvas,
    outline: &skia_safe::Path,
    mut paint: Paint,
    item: &ShapeItem,
    blend: Option<&Blend>,
) {
    if let Some(blend) = blend {
        let stops = [paint.color(), blend.colors[0], blend.colors[1]];
        let bounds = *outline.bounds();
        let shader = gradient::shader(&item.gradient_type, bounds, stops, blend.angle);
        // The paint keeps its color, whose alpha applies to the gradient.
        paint.set_shader(shader);
    }
    canvas.draw_path(outline, &paint);
}

impl Painter<'_, '_> {
    pub(crate) fn shape(&mut self, item: &ShapeItem) {
        let scale = self.context.scale;
        let area = path::Area {
            x: position(item.base.x, scale),
            y: position(item.base.y, scale),
            width: position(item.width, scale),
            height: position(item.height, scale),
        };
        let mut outline = path::outline(&item.shape_type, area, item.corner_radius);
        if item.base.rotation != 0 {
            let (x, y) = area.centre();
            let centre = Point::new(x as f32, y as f32);
            let turn = Matrix::rotate_deg_pivot(item.base.rotation as f32, centre);
            outline = outline.make_transform(&turn);
        }
        let angle = self.shapes.angle(item, self.context.charts.now);
        let further = [&item.gradient_color, &item.gradient_color2].map(|color| optional(color));
        let blend = match further {
            [Some(first), Some(second)] if item.show_gradient => Some(Blend {
                colors: [first, second],
                angle,
            }),
            _ => None,
        };
        if let Some(color) = optional(&item.fill_color).filter(|_| item.show_fill) {
            draw(self.canvas, &outline, fill(color), item, blend.as_ref());
        }
        if let Some(color) = optional(&item.frame_color).filter(|_| item.show_frame) {
            let paint = stroke(color, item.frame_thickness as f32 * scale);
            draw(self.canvas, &outline, paint, item, blend.as_ref());
        }
    }

    /// A guide, when the caller shows them: a line centred on its position, which is not
    /// rounded to pixels.
    pub(crate) fn guide(&mut self, item: &GuideItem) {
        let Some(color) = optional(&item.color).filter(|_| self.decorations.guides) else {
            return;
        };
        let scale = self.context.scale;
        let (x, y) = (item.base.x as f32 * scale, item.base.y as f32 * scale);
        let half = f64::from(item.length as f32 * scale / 2.0);
        let radians = f64::from(item.base.rotation) * PI / 180.0;
        let dx = (radians.cos() * half) as f32;
        let dy = (radians.sin() * half) as f32;
        let ends = (Point::new(x - dx, y - dy), Point::new(x + dx, y + dy));
        self.canvas.draw_line(ends.0, ends.1, &stroke(color, 1.0));
    }
}
