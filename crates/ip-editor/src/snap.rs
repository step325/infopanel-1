//! Where the pointer of a drag puts an item: the axis kept with Shift, the step and the
//! guides (`Window_MouseMove`, `ApplyGuideSnap`).

use std::f64::consts::PI;

use ip_dotnet::math::{round_even, to_i32};
use ip_model::DisplayItem;

use crate::geometry::Point;
use crate::node::{ItemId, Node};

/// Movement after which Shift chooses its axis, in pixels.
const LOCK_THRESHOLD: f64 = 4.0;

/// Distance within which a guide attracts the position of an item, in pixels.
const GUIDE_REACH: f64 = 5.0;

/// The only direction of a drag with Shift.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Axis {
    Horizontal,
    Vertical,
}

/// The pointer as the drag sees it: with Shift it keeps to the axis it first moved
/// along, until Shift is let go.
pub(crate) fn locked(lock: &mut Option<Axis>, shift: bool, origin: Point, point: Point) -> Point {
    if !shift {
        *lock = None;
        return point;
    }
    let (dx, dy) = ((point.x - origin.x).abs(), (point.y - origin.y).abs());
    if lock.is_none() && (dx >= LOCK_THRESHOLD || dy >= LOCK_THRESHOLD) {
        *lock = Some(if dx >= dy {
            Axis::Horizontal
        } else {
            Axis::Vertical
        });
    }
    match lock {
        Some(Axis::Horizontal) => Point::new(point.x, origin.y),
        Some(Axis::Vertical) => Point::new(origin.x, point.y),
        None => point,
    }
}

/// A coordinate cut to a whole pixel and then brought to a multiple of the step, with
/// halves going to the even multiple.
pub(crate) fn to_step(value: f64, step: i32) -> i32 {
    let step = f64::from(step);
    to_i32(round_even(f64::from(to_i32(value)) / step) * step)
}

/// The position moved onto the guides near it. Only the visible guides of the top level
/// count, each as an endless line; what attracts is the origin of the item.
pub(crate) fn to_guides(rows: &[Node], dragged: ItemId, (x, y): (i32, i32)) -> (i32, i32) {
    let (x, y) = (f64::from(x), f64::from(y));
    let (mut dx, mut dy) = (0.0, 0.0);
    for node in rows.iter().filter(|node| node.id != dragged) {
        let DisplayItem::Guide(guide) = &node.item else {
            continue;
        };
        if guide.base.hidden {
            continue;
        }
        let radians = f64::from(guide.base.rotation) * PI / 180.0;
        let (nx, ny) = (-radians.sin(), radians.cos());
        let distance = (x - f64::from(guide.base.x)) * nx + (y - f64::from(guide.base.y)) * ny;
        if distance.abs() <= GUIDE_REACH {
            dx += -distance * nx;
            dy += -distance * ny;
        }
    }
    (to_i32(round_even(x + dx)), to_i32(round_even(y + dy)))
}
