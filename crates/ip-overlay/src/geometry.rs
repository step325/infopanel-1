//! Points of the desktop and the border of a window that resizes it.

use ip_platform::Rect;

/// The border of `DisplayWindow.xaml:31`, in units of 1/96 inch.
const BORDER: u32 = 10;

/// The DPI of a monitor without scaling.
const PLAIN_DPI: u32 = 96;

/// The largest width or height of a window (`DisplayWindow.xaml:13-14`).
pub const MAX_SIDE: i32 = 10_000;

/// A point in physical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Point {
    /// From the left.
    pub x: i32,
    /// From the top.
    pub y: i32,
}

/// The part of a window a point is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    /// Not on the border.
    Inside,
    /// The left side.
    Left,
    /// The right side.
    Right,
    /// The top side.
    Top,
    /// The bottom side.
    Bottom,
    /// The top left corner.
    TopLeft,
    /// The top right corner.
    TopRight,
    /// The bottom left corner.
    BottomLeft,
    /// The bottom right corner.
    BottomRight,
}

/// The width in pixels of the border that resizes, on a monitor of `dpi`.
pub fn border_width(dpi: u32) -> i32 {
    let dpi = if dpi == 0 { PLAIN_DPI } else { dpi };
    let pixels = (BORDER.saturating_mul(dpi) + PLAIN_DPI / 2) / PLAIN_DPI;
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

/// Where `at` falls along one axis: before the far border, in it, or neither.
fn side(from: i32, length: i32, at: i32, border: i32) -> Option<bool> {
    let offset = i64::from(at) - i64::from(from);
    if offset < 0 || offset >= i64::from(length) {
        None
    } else if offset < i64::from(border) {
        Some(false)
    } else {
        (offset >= i64::from(length) - i64::from(border)).then_some(true)
    }
}

/// Whether `at` is in `rect`: the right and bottom edges are outside.
pub(crate) fn holds(rect: Rect, at: Point) -> bool {
    let within = |from: i32, length: i32, at: i32| {
        at >= from && i64::from(at) < i64::from(from) + i64::from(length)
    };
    within(rect.x, rect.width, at.x) && within(rect.y, rect.height, at.y)
}

/// The part of the window `rect` under `at`, with a border `border` pixels wide. A point
/// outside the window is on no side.
pub fn zone_at(rect: Rect, at: Point, border: i32) -> Zone {
    if !holds(rect, at) {
        return Zone::Inside;
    }
    let across = side(rect.x, rect.width, at.x, border);
    let down = side(rect.y, rect.height, at.y, border);
    match (across, down) {
        (Some(false), Some(false)) => Zone::TopLeft,
        (Some(true), Some(false)) => Zone::TopRight,
        (Some(false), Some(true)) => Zone::BottomLeft,
        (Some(true), Some(true)) => Zone::BottomRight,
        (Some(false), None) => Zone::Left,
        (Some(true), None) => Zone::Right,
        (None, Some(false)) => Zone::Top,
        (None, Some(true)) => Zone::Bottom,
        (None, None) => Zone::Inside,
    }
}
