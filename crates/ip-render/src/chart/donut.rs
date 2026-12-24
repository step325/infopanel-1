//! The donut (`SkiaGraphics.FillDonut`): a ring or a part of one, from the angle 0 at the
//! right, clockwise. The rotation of the item turns the bitmap afterwards.

use ip_model::DonutItem;
use skia_safe::{Canvas, Color, Path, PathBuilder, PathDirection, Point, Rect};

use crate::RenderError;
use crate::color::color;
use crate::paint::{fill, stroke};

/// The two radii of the ring; the centre is at `(1 + outer, 1 + outer)`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ring {
    outer: f32,
    inner: f32,
    centre: Point,
}

/// The radius comes from the width alone, one pixel short of its half.
fn ring(width: i32, thickness: i32) -> Option<Ring> {
    let radius = width / 2 - 1;
    if radius < 0 {
        return None;
    }
    let thickness = thickness.clamp(0, radius);
    let centre = (1 + radius) as f32;
    Some(Ring {
        outer: radius as f32,
        inner: (radius - thickness) as f32,
        centre: Point::new(centre, centre),
    })
}

fn square(centre: Point, radius: f32) -> Rect {
    let Point { x, y } = centre;
    Rect::new(x - radius, y - radius, x + radius, y + radius)
}

/// The whole ring: two circles in opposite directions.
fn annulus(centre: Point, outer: f32, inner: f32) -> Path {
    let mut builder = PathBuilder::new();
    builder.add_circle(centre, outer, PathDirection::CW);
    builder.add_circle(centre, inner, PathDirection::CCW);
    builder.detach()
}

/// A part of the ring from angle 0: out along the outer arc, back along the inner one.
fn sector(ring: Ring, sweep: f32) -> Path {
    let mut builder = PathBuilder::new();
    builder.arc_to(square(ring.centre, ring.outer), 0.0, sweep, false);
    builder.arc_to(square(ring.centre, ring.inner), sweep, -sweep, false);
    builder.close();
    builder.detach()
}

/// The one pixel border of a part of the ring: two arcs and the two ends.
fn outline(canvas: &Canvas, ring: Ring, sweep: f32, color: Color) {
    let paint = stroke(color, 1.0);
    let (outer, inner) = (ring.outer - 0.5, ring.inner + 0.5);
    for radius in [outer, inner] {
        let mut builder = PathBuilder::new();
        builder.add_arc(square(ring.centre, radius), 0.0, sweep);
        canvas.draw_path(&builder.detach(), &paint);
    }
    for degrees in [0.0, sweep] {
        let angle = f64::from(degrees * std::f32::consts::PI / 180.0);
        let (sin, cos) = (angle.sin() as f32, angle.cos() as f32);
        let at = |radius: f32| {
            let centre = ring.centre;
            Point::new(centre.x + radius * cos, centre.y + radius * sin)
        };
        canvas.draw_line(at(inner), at(outer), &paint);
    }
}

/// The border of a whole ring: two filled rings a pixel wide, smoother than two lines.
fn borders(canvas: &Canvas, ring: Ring, color: Color) {
    let paint = fill(color);
    let outer = annulus(ring.centre, ring.outer, (ring.outer - 1.0).max(0.0));
    canvas.draw_path(&outer, &paint);
    let inner = annulus(ring.centre, ring.inner + 1.0, ring.inner.max(0.0));
    canvas.draw_path(&inner, &paint);
}

pub(super) fn draw(canvas: &Canvas, item: &DonutItem, percentage: i32) -> Result<(), RenderError> {
    let chart = &item.chart;
    let ring = ring(chart.width, item.thickness).ok_or(RenderError::Donut(chart.width))?;
    let whole = item.span == 360;
    let full = || annulus(ring.centre, ring.outer, ring.inner);
    let part = |sweep| sector(ring, sweep);
    let background = match chart.background {
        true => color(&chart.background_color)?,
        false => Color::TRANSPARENT,
    };
    let behind = if whole {
        full()
    } else {
        part(item.span as f32)
    };
    canvas.draw_path(&behind, &fill(background));
    let percentage = percentage.clamp(0, 100);
    if percentage > 0 {
        let sweep = percentage.saturating_mul(item.span) as f32 / 100.0;
        let value = if whole && percentage == 100 {
            full()
        } else {
            part(sweep)
        };
        canvas.draw_path(&value, &fill(color(&chart.color)?));
    }
    if chart.frame {
        let around = color(&chart.frame_color)?;
        if whole {
            borders(canvas, ring, around);
        } else {
            outline(canvas, ring, item.span as f32, around);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use skia_safe::Point;

    use super::{Ring, ring};

    #[test]
    fn the_ring_is_a_pixel_inside_half_the_width_deduced() {
        let expected = Ring {
            outer: 49.0,
            inner: 39.0,
            centre: Point::new(50.0, 50.0),
        };
        assert_eq!(ring(100, 10), Some(expected));
        assert_eq!(ring(100, 80).map(|ring| ring.inner), Some(0.0));
        assert_eq!(ring(3, 10).map(|ring| ring.outer), Some(0.0));
        assert_eq!(ring(1, 10), None);
    }
}
