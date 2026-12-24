//! Moving with the arrows, by the step chosen in the editor.

use std::time::Instant;

use crate::session::EditSession;

/// An arrow key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrow {
    /// Up.
    Up,
    /// Down.
    Down,
    /// Left.
    Left,
    /// Right.
    Right,
}

/// How far an arrow moves (`SharedModel.MoveValue`). It is not saved, and it is the
/// same for every profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveStep(i32);

impl Default for MoveStep {
    fn default() -> Self {
        Self(5)
    }
}

impl MoveStep {
    /// The step in pixels of the profile.
    pub fn pixels(self) -> i32 {
        self.0
    }

    /// The step of the next press of its button: 1, 5, 10, 20 and again.
    #[must_use]
    pub fn next(self) -> Self {
        Self(match self.0 {
            1 => 5,
            5 => 10,
            10 => 20,
            _ => 1,
        })
    }
}

impl EditSession {
    /// Moves the selected items with an arrow. Locked items stay, unlike in the
    /// original. During a drag the items follow the pointer no more, but letting go
    /// still applies the rule of the groups; the C# program also keeps them following.
    pub fn nudge(&mut self, arrow: Arrow, step: MoveStep, now: Instant) {
        self.stop_following();
        let by = step.pixels();
        let (dx, dy) = match arrow {
            Arrow::Up => (0, -by),
            Arrow::Down => (0, by),
            Arrow::Left => (-by, 0),
            Arrow::Right => (by, 0),
        };
        self.move_selected(dx, dy, now);
    }
}
