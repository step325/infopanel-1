//! Moving items on the canvas, and in and out of groups by dragging them
//! (`DisplayWindow.xaml.cs`). Snapping is left to whoever turns the pointer into a
//! movement; the size of an item to whoever draws it.

mod regroup;

use std::time::Instant;

use crate::session::EditSession;

/// The rectangle an item covers on the canvas.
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
}

impl EditSession {
    /// Moves the selected items that are visible and not locked. Movements closer than
    /// 400 ms, or of the same drag, are one step.
    pub fn move_selected(&mut self, dx: i32, dy: i32, now: Instant) {
        let selected = self.selected_ids();
        self.change(Some(now), |tree, _| {
            for id in selected {
                let Some(node) = tree.find_mut(id) else {
                    continue;
                };
                let fixed = node.is_locked() || node.is_hidden();
                if let Some(base) = crate::base_mut(&mut node.item).filter(|_| !fixed) {
                    base.x = base.x.saturating_add(dx);
                    base.y = base.y.saturating_add(dy);
                }
            }
        });
    }
}
