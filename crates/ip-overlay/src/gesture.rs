//! The rectangle a window takes while the user drags it or its border. The original
//! leaves this to Windows (`DragMove` and `WindowChrome`); doing it here keeps every
//! press a client one, which the editor needs.

use ip_platform::Rect;

use crate::{MAX_SIDE, Point, Zone};

/// A side that follows the pointer: the left or top one, or the right or bottom one.
#[derive(Debug, Clone, Copy)]
enum Side {
    Near,
    Far,
}

/// A drag of a window that has not ended.
#[derive(Debug, Clone, Copy)]
pub struct Gesture {
    /// `None` for both when the window is moved.
    across: Option<Side>,
    down: Option<Side>,
    start: Rect,
    from: Point,
    min: (i32, i32),
}

/// The sides a zone drags.
fn sides(zone: Zone) -> (Option<Side>, Option<Side>) {
    let across = match zone {
        Zone::Left | Zone::TopLeft | Zone::BottomLeft => Some(Side::Near),
        Zone::Right | Zone::TopRight | Zone::BottomRight => Some(Side::Far),
        Zone::Inside | Zone::Top | Zone::Bottom => None,
    };
    let down = match zone {
        Zone::Top | Zone::TopLeft | Zone::TopRight => Some(Side::Near),
        Zone::Bottom | Zone::BottomLeft | Zone::BottomRight => Some(Side::Far),
        Zone::Inside | Zone::Left | Zone::Right => None,
    };
    (across, down)
}

/// Position and length along one axis after the pointer went `by` along it. A window
/// smaller than `min` already is not made to jump to it.
fn stretch(side: Option<Side>, at: i32, length: i32, by: i32, min: i32) -> (i32, i32) {
    let smallest = min.min(length).clamp(1, MAX_SIDE);
    let within = |wanted: i32| wanted.clamp(smallest, MAX_SIDE);
    match side {
        None => (at, length),
        Some(Side::Far) => (at, within(length.saturating_add(by))),
        Some(Side::Near) => {
            let new = within(length.saturating_sub(by));
            (at.saturating_add(length).saturating_sub(new), new)
        }
    }
}

impl Gesture {
    /// A drag of the whole window, which was at `start` when `from` was pressed.
    pub fn moving(start: Rect, from: Point) -> Self {
        Self {
            across: None,
            down: None,
            start,
            from,
            min: (1, 1),
        }
    }

    /// A drag of the border `zone`; the size does not go below `min`.
    pub fn resizing(zone: Zone, start: Rect, from: Point, min: (i32, i32)) -> Self {
        let (across, down) = sides(zone);
        Self {
            across,
            down,
            start,
            from,
            min,
        }
    }

    /// Whether the border is being dragged.
    pub fn resizes(&self) -> bool {
        self.across.is_some() || self.down.is_some()
    }

    /// The rectangle with the pointer at `to`.
    pub fn follow(&self, to: Point) -> Rect {
        let by = (
            to.x.saturating_sub(self.from.x),
            to.y.saturating_sub(self.from.y),
        );
        let start = self.start;
        if !self.resizes() {
            return Rect {
                x: start.x.saturating_add(by.0),
                y: start.y.saturating_add(by.1),
                ..start
            };
        }
        let (x, width) = stretch(self.across, start.x, start.width, by.0, self.min.0);
        let (y, height) = stretch(self.down, start.y, start.height, by.1, self.min.1);
        Rect {
            x,
            y,
            width,
            height,
        }
    }
}
