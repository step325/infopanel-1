//! Points and rectangles of the canvas, in pixels of the profile.

use std::f64::consts::PI;

use ip_model::DisplayItem;

/// A position in pixels of the profile, such as that of the pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// From the left.
    pub x: f64,
    /// From the top.
    pub y: f64,
}

impl Point {
    /// From its two coordinates.
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

/// The rectangle an item covers on the canvas, before its rotation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    /// Left side.
    pub left: f32,
    /// Top side.
    pub top: f32,
    /// Right side.
    pub right: f32,
    /// Bottom side.
    pub bottom: f32,
}

/// What an item covers, as whoever draws it knows (`DisplayItem.EvaluateBounds`); `None`
/// if it covers nothing.
pub type Measure<'a> = &'a dyn Fn(&DisplayItem) -> Option<Bounds>;

impl Bounds {
    /// From its four sides.
    pub fn new(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// The smallest rectangle holding both.
    pub(crate) fn union(self, other: Self) -> Self {
        Self::new(
            self.left.min(other.left),
            self.top.min(other.top),
            self.right.max(other.right),
            self.bottom.max(other.bottom),
        )
    }

    /// Whether they overlap; touching sides do not (`SKRect.IntersectsWith`).
    pub(crate) fn intersects(self, other: Self) -> bool {
        self.left < other.right
            && self.right > other.left
            && self.top < other.bottom
            && self.bottom > other.top
    }

    /// The center, computed in single precision as `SKRect.MidX` and `MidY` are.
    pub(crate) fn center(self) -> Point {
        let x = self.left + (self.right - self.left) / 2.0;
        let y = self.top + (self.bottom - self.top) / 2.0;
        Point::new(f64::from(x), f64::from(y))
    }
}

/// A vector turned clockwise on the screen, as items are rotated.
pub(crate) fn rotate(vector: Point, degrees: i32) -> Point {
    let radians = f64::from(degrees) * PI / 180.0;
    let (sin, cos) = radians.sin_cos();
    Point::new(
        vector.x * cos - vector.y * sin,
        vector.x * sin + vector.y * cos,
    )
}

/// A point as seen by an item that is turned around `center`.
pub(crate) fn local(point: Point, center: Point, rotation: i32) -> Point {
    let from_center = Point::new(point.x - center.x, point.y - center.y);
    rotate(from_center, rotation.saturating_neg())
}

/// Whether a point is on an item of these bounds rotated around its center
/// (`DisplayItem.ContainsPoint`).
pub fn contains(bounds: Bounds, rotation: i32, point: Point) -> bool {
    let at = local(point, bounds.center(), rotation);
    let half_width = f64::from(bounds.right - bounds.left) / 2.0;
    let half_height = f64::from(bounds.bottom - bounds.top) / 2.0;
    (-half_width..=half_width).contains(&at.x) && (-half_height..=half_height).contains(&at.y)
}
