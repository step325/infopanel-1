//! The lists to go back to and forward to.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use crate::tree::Tree;

/// Steps kept for a profile.
const DEPTH: usize = 50;

/// Changes closer than this to the one before belong to its step.
const BURST: Duration = Duration::from_millis(400);

#[derive(Debug, Default)]
pub(crate) struct History {
    undo: VecDeque<Tree>,
    redo: Vec<Tree>,
    /// When the last change that may be joined was made.
    burst: Option<Instant>,
    /// Inside a gesture: whether its step is already kept.
    gesture: Option<bool>,
}

impl History {
    /// Keeps the list as it was before a change. `joinable` is the time of a change
    /// that may share a step with those around it; a change of the list itself, such as
    /// adding or removing, has none and is always a step of its own.
    pub(crate) fn record(&mut self, before: Tree, joinable: Option<Instant>) {
        self.redo.clear();
        let joins = match self.gesture {
            Some(kept) => {
                self.gesture = Some(true);
                kept
            }
            None => joinable
                .zip(self.burst)
                .is_some_and(|(now, last)| now.saturating_duration_since(last) <= BURST),
        };
        self.burst = joinable;
        if joins {
            return;
        }
        if self.undo.len() == DEPTH {
            self.undo.pop_front();
        }
        self.undo.push_back(before);
    }

    /// Everything until [`History::end_gesture`] is one step.
    pub(crate) fn begin_gesture(&mut self) {
        self.gesture = Some(false);
    }

    /// The next change belongs to the step before it.
    pub(crate) fn join_last(&mut self) {
        self.gesture = Some(true);
    }

    pub(crate) fn end_gesture(&mut self) {
        self.gesture = None;
        self.burst = None;
    }

    pub(crate) fn undo(&mut self, current: &mut Tree) -> bool {
        let Some(before) = self.undo.pop_back() else {
            return false;
        };
        self.redo.push(std::mem::replace(current, before));
        self.end_gesture();
        true
    }

    pub(crate) fn redo(&mut self, current: &mut Tree) -> bool {
        let Some(after) = self.redo.pop() else {
            return false;
        };
        self.undo.push_back(std::mem::replace(current, after));
        self.end_gesture();
        true
    }

    pub(crate) fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub(crate) fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}
