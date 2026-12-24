//! The outlines of the shapes, with the integer centre and half sides of `PanelDraw`.

use std::f64::consts::PI;

use ip_model::ShapeType;
use skia_safe::{Path, PathBuilder, Point, RRect, Rect};

/// Where a shape goes, in whole pixels of the frame.
#[derive(Debug, Clone, Copy)]
pub(super) struct Area {
    pub(super) x: i32,
    pub(super) y: i32,
    pub(super) width: i32,
    pub(super) height: i32,
}

impl Area {
    /// The centre the shapes are built and turned around.
    pub(super) fn centre(&self) -> (i32, i32) {
        let x = self.x.saturating_add(self.width / 2);
        (x, self.y.saturating_add(self.height / 2))
    }

    fn rect(&self) -> Rect {
        let (x, y) = (self.x as f32, self.y as f32);
        Rect::from_xywh(x, y, self.width as f32, self.height as f32)
    }

    /// Left, top, right and bottom.
    fn edges(&self) -> (f32, f32, f32, f32) {
        let right = self.x.saturating_add(self.width) as f32;
        let bottom = self.y.saturating_add(self.height) as f32;
        (self.x as f32, self.y as f32, right, bottom)
    }
}

fn polygon(points: &[(f32, f32)]) -> Path {
    let mut builder = PathBuilder::new();
    for (at, &point) in points.iter().enumerate() {
        match at {
            0 => builder.move_to(Point::from(point)),
            _ => builder.line_to(Point::from(point)),
        };
    }
    builder.close();
    builder.detach()
}

/// The angle of the corner `index`, `step` degrees apart, the first one at the top.
fn corner(index: i32, step: i32) -> f64 {
    f64::from(index * step - 90) * PI / 180.0
}

/// A regular polygon stretched to the area.
fn regular(area: Area, sides: i32) -> Path {
    let (cx, cy) = area.centre();
    let (sx, sy) = (area.width / 2, area.height / 2);
    let at = |index| {
        let angle = corner(index, 360 / sides);
        let x = f64::from(cx) + f64::from(sx) * angle.cos();
        (
            x as f32,
            (f64::from(cy) + f64::from(sy) * angle.sin()) as f32,
        )
    };
    polygon(&(0..sides).map(at).collect::<Vec<_>>())
}

fn star(area: Area) -> Path {
    let (cx, cy) = area.centre();
    let (sx, sy) = (area.width / 2, area.height / 2);
    let at = |index: i32| {
        let angle = corner(index, 36);
        let radius: f32 = if index % 2 == 0 { 1.0 } else { 0.382 };
        let x = (f64::from(radius * sx as f32) * angle.cos()) as f32;
        let y = (f64::from(radius * sy as f32) * angle.sin()) as f32;
        (cx as f32 + x, cy as f32 + y)
    };
    polygon(&(0..10).map(at).collect::<Vec<_>>())
}

fn plus(area: Area) -> Path {
    let (cx, cy) = area.centre();
    let thickness = area.width.min(area.height) / 3;
    let top = cy.saturating_sub(thickness / 2);
    let left = cx.saturating_sub(thickness / 2);
    let (low, high) = (
        top.saturating_add(thickness),
        left.saturating_add(thickness),
    );
    let (x, y, right, bottom) = area.edges();
    let [left, high, top, low] = [left, high, top, low].map(|side| side as f32);
    polygon(&[
        (left, y),
        (high, y),
        (high, top),
        (right, top),
        (right, low),
        (high, low),
        (high, bottom),
        (left, bottom),
        (left, low),
        (x, low),
        (x, top),
        (left, top),
    ])
}

/// The shapes with straight sides placed at fractions of the area.
fn slanted(area: Area, shape: &ShapeType) -> Path {
    let (x, y, right, bottom) = area.edges();
    let (width, height) = (area.width as f32, area.height as f32);
    let centre = area.centre().0 as f32;
    match shape {
        ShapeType::Triangle => polygon(&[(centre, y), (x, bottom), (right, bottom)]),
        ShapeType::Arrow => {
            let head = y + height * 0.4;
            let (inner, outer) = (x + width * 0.25, x + width * 0.75);
            polygon(&[
                (centre, y),
                (right, head),
                (outer, head),
                (outer, bottom),
                (inner, bottom),
                (inner, head),
                (x, head),
            ])
        }
        ShapeType::Trapezoid => {
            let inset = width * 0.2;
            let top = [(x + inset, y), (right - inset, y)];
            polygon(&[top[0], top[1], (right, bottom), (x, bottom)])
        }
        _ => {
            let skew = width * 0.25;
            let lower = (right - skew, bottom);
            polygon(&[(x + skew, y), (right, y), lower, (x, bottom)])
        }
    }
}

/// The path of a shape, before its rotation; empty for a kind nobody knows.
pub(super) fn outline(shape: &ShapeType, area: Area, corner_radius: i32) -> Path {
    let mut builder = PathBuilder::new();
    match shape {
        ShapeType::Rectangle => {
            builder.add_rect(area.rect(), None, None);
        }
        // `SKPath.AddRoundRect` adds nothing for a negative radius.
        ShapeType::Capsule if corner_radius >= 0 => {
            let radius = corner_radius as f32;
            let rounded = RRect::new_rect_xy(area.rect(), radius, radius);
            builder.add_rrect(rounded, None, None);
        }
        ShapeType::Ellipse => {
            builder.add_oval(area.rect(), None, None);
        }
        ShapeType::Pentagon => return regular(area, 5),
        ShapeType::Hexagon => return regular(area, 6),
        ShapeType::Octagon => return regular(area, 8),
        ShapeType::Star => return star(area),
        ShapeType::Plus => return plus(area),
        ShapeType::Triangle
        | ShapeType::Arrow
        | ShapeType::Trapezoid
        | ShapeType::Parallelogram => return slanted(area, shape),
        ShapeType::Capsule | ShapeType::Unknown(_) => {}
    }
    builder.detach()
}

#[cfg(test)]
mod tests;
