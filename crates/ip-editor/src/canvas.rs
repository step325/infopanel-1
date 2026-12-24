//! Moving items on the canvas, and in and out of groups by dragging them
//! (`DisplayWindow.xaml.cs`). Turning the pointer into a movement is in
//! [`crate::Pointer`]; the size of an item is up to whoever draws it.

mod regroup;

use std::time::Instant;

use crate::node::{ItemId, Node};
use crate::session::EditSession;
use crate::tree::Tree;

/// A drag or a resize that has not ended.
#[derive(Debug)]
pub(crate) struct UnderWay {
    /// Tells it from every other gesture, of this session and of the others.
    number: u64,
    /// The list as it was when it began.
    origin: Tree,
    /// A change made meanwhile stopped the items from following the pointer.
    stopped: bool,
    /// The group under the items at the last movement of the pointer.
    hovered: Option<ItemId>,
}

impl EditSession {
    /// Moves the selected items that are visible and not locked: between
    /// [`EditSession::begin_drag`] and [`EditSession::end_drag`] it is a movement of the
    /// drag. Movements closer than 400 ms, or of the same drag, are one step.
    pub fn move_selected(&mut self, dx: i32, dy: i32, now: Instant) {
        self.move_where(dx, dy, now, |node| !node.is_locked() && !node.is_hidden());
    }

    /// Moves those of the selected items `moves` says, as one movement of the gesture.
    pub(crate) fn move_where(&mut self, dx: i32, dy: i32, now: Instant, moves: fn(&Node) -> bool) {
        let selected = self.selected_ids();
        self.follow(now, |tree, _| {
            for id in selected {
                let Some(node) = tree.find_mut(id) else {
                    continue;
                };
                let fixed = !moves(node);
                if let Some(base) = crate::base_mut(&mut node.item).filter(|_| !fixed) {
                    base.x = base.x.saturating_add(dx);
                    base.y = base.y.saturating_add(dy);
                }
            }
        });
    }

    /// The number of the drag or resize under way, if there is one.
    pub(crate) fn gesture_number(&self) -> Option<u64> {
        self.under_way.as_ref().map(|gesture| gesture.number)
    }

    /// Whether the items of the gesture under way still follow the pointer.
    pub(crate) fn follows(&self) -> bool {
        self.under_way
            .as_ref()
            .is_some_and(|gesture| !gesture.stopped)
    }

    /// Closes the step of the gesture before a change from the panels, and stops the
    /// items from following the pointer, which would overwrite it: a choice of ours. It
    /// also keeps a gesture left open from taking in what follows. Letting go still
    /// applies the rule of the groups. The arrows do not come through here.
    pub(crate) fn stop_following(&mut self) {
        if let Some(gesture) = self.under_way.as_mut().filter(|gesture| !gesture.stopped) {
            gesture.stopped = true;
            self.history.end_gesture();
        }
    }

    /// Ends the gesture without changing groups.
    pub(crate) fn finish_gesture(&mut self) {
        self.under_way = None;
        self.history.end_gesture();
    }
}
