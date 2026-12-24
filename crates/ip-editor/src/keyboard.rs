//! The keyboard of the editor. The Windows program acts on the arrows and Delete when
//! they are let go, so a held arrow does not repeat; the interface should call on
//! release, and not while a text box has the keyboard.

use std::time::Instant;

use crate::arrows::{Arrow, MoveStep};
use crate::session::EditSession;

/// A key, or a combination, the editor answers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKey {
    /// Delete: removes what is selected.
    Delete,
    /// Arrow up.
    Up,
    /// Arrow down.
    Down,
    /// Arrow left.
    Left,
    /// Arrow right.
    Right,
    /// Ctrl+Z.
    Undo,
    /// Ctrl+Y or Ctrl+Shift+Z.
    Redo,
}

impl EditSession {
    /// Does what the key does. Delete, undo and redo end a drag under way; an arrow
    /// does not, see [`EditSession::nudge`].
    pub fn key(&mut self, key: EditKey, step: MoveStep, now: Instant) {
        let arrow = match key {
            EditKey::Up => Arrow::Up,
            EditKey::Down => Arrow::Down,
            EditKey::Left => Arrow::Left,
            EditKey::Right => Arrow::Right,
            EditKey::Delete | EditKey::Undo | EditKey::Redo => {
                self.finish_gesture();
                match key {
                    EditKey::Delete => self.delete_selected(),
                    EditKey::Undo => drop(self.undo()),
                    _ => drop(self.redo()),
                }
                return;
            }
        };
        self.nudge(arrow, step, now);
    }
}
