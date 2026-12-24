//! Moving items on the canvas, and in and out of groups by dragging them
//! (`DisplayWindow.xaml.cs`). Turning the pointer into a movement is in
//! [`crate::Pointer`]; the size of an item is up to whoever draws it.

mod regroup;

use std::time::Instant;

use crate::session::EditSession;

impl EditSession {
    /// Moves the selected items that are visible and not locked: between
    /// [`EditSession::begin_drag`] and [`EditSession::end_drag`] it is a movement of the
    /// drag. Movements closer than 400 ms, or of the same drag, are one step.
    pub fn move_selected(&mut self, dx: i32, dy: i32, now: Instant) {
        let selected = self.selected_ids();
        self.follow(now, |tree, _| {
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

    /// Whether a drag or a resize is under way; undo ends it.
    pub(crate) fn in_gesture(&self) -> bool {
        self.drag_origin.is_some()
    }

    /// Closes the step of a gesture without changing groups.
    pub(crate) fn finish_gesture(&mut self) {
        self.drag_origin = None;
        self.history.end_gesture();
    }
}
