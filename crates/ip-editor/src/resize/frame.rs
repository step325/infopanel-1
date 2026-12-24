//! The eight handles and the rectangle they belong to.

use ip_model::DisplayItem;

use super::size;
use crate::geometry::{Measure, Point, rotate};

/// A corner or the middle of a side of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handle {
    /// Top left corner.
    NorthWest,
    /// Top side.
    North,
    /// Top right corner.
    NorthEast,
    /// Right side.
    East,
    /// Bottom right corner.
    SouthEast,
    /// Bottom side.
    South,
    /// Bottom left corner.
    SouthWest,
    /// Left side.
    West,
}

impl Handle {
    pub(super) const ALL: [Self; 8] = [
        Self::NorthWest,
        Self::North,
        Self::NorthEast,
        Self::East,
        Self::SouthEast,
        Self::South,
        Self::SouthWest,
        Self::West,
    ];

    /// Which way it lies from the center of the item: -1, 0 or 1 on each axis, before
    /// the rotation.
    pub fn direction(self) -> (i8, i8) {
        match self {
            Self::NorthWest => (-1, -1),
            Self::North => (0, -1),
            Self::NorthEast => (1, -1),
            Self::East => (1, 0),
            Self::SouthEast => (1, 1),
            Self::South => (0, 1),
            Self::SouthWest => (-1, 1),
            Self::West => (-1, 0),
        }
    }
}

/// The rectangle whose sides the handles move: the bounds without the glow of a text,
/// by its center and size.
#[derive(Debug, Clone, Copy)]
pub(super) struct Frame {
    pub(super) center: Point,
    pub(super) width: f64,
    pub(super) height: f64,
    pub(super) rotation: i32,
}

impl Frame {
    pub(super) fn of(item: &DisplayItem, measure: Measure) -> Option<Self> {
        let bounds = measure(item)?;
        let glow = 2.0 * size::glow(item);
        Some(Self {
            center: bounds.center(),
            width: f64::from(bounds.right - bounds.left) - glow,
            height: f64::from(bounds.bottom - bounds.top) - glow,
            rotation: item.base()?.rotation,
        })
    }

    /// The point of the canvas at these fractions of the size from the center.
    pub(super) fn at(&self, fx: f64, fy: f64) -> Point {
        let offset = rotate(Point::new(fx * self.width, fy * self.height), self.rotation);
        Point::new(self.center.x + offset.x, self.center.y + offset.y)
    }

    pub(super) fn handle(&self, handle: Handle) -> Point {
        let (sx, sy) = handle.direction();
        self.at(f64::from(sx) / 2.0, f64::from(sy) / 2.0)
    }
}
