//! The pointer on a canvas: what a press starts, what a movement does and what letting
//! go finishes. The interface must keep capturing the mouse while a button is down, so
//! that every press has its release.

mod press;

use std::time::Instant;

use crate::arrows::MoveStep;
use crate::drag::Drag;
use crate::geometry::{Measure, Point};
use crate::node::ItemId;
use crate::resize::{Handle, Resize};
use crate::session::EditSession;

/// Which canvas the pointer is on. The rule decided for the editor, "the left click
/// selects, the middle button keeps working as in the original", is read here one surface
/// at a time, which the owner has still to confirm: the original has the middle button on
/// the overlay only, and there its left button does not select.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// The window on the desktop, with the rules of the Windows program: the middle
    /// button chooses, the left one drags the selection or the window.
    Overlay,
    /// The canvas inside the editor: the left button chooses, drags and resizes.
    Canvas,
}

/// A mouse button the editor answers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// The main button.
    Left,
    /// The wheel button.
    Middle,
}

/// What is held down on the keyboard while the pointer is used.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    /// Shift keeps a drag on one axis.
    pub shift: bool,
    /// Ctrl or Shift at a press add to the selection. The Windows program reads the left
    /// ones only; the interface may pass either side.
    pub extend: bool,
}

/// What the pointer needs from the interface.
#[derive(Clone, Copy)]
pub struct Stage<'a> {
    /// The size of each item.
    pub measure: Measure<'a>,
    /// The step drags snap to.
    pub step: MoveStep,
    /// How far from the middle of a handle a press still takes it, in pixels of the
    /// profile: half the handle on the screen divided by the zoom.
    pub handle_reach: f64,
    /// The time of the event.
    pub now: Instant,
}

/// What a press started.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pressed {
    /// Nothing is chosen.
    Nothing,
    /// The selection changed, nothing is dragged.
    Selected,
    /// The selection follows the pointer.
    Drag,
    /// One side or corner of the selected item follows the pointer.
    Resize(Handle),
    /// The interface has to move the window of the profile.
    MoveWindow,
}

#[derive(Debug)]
enum Gesture {
    Drag(Drag),
    Resize(Box<Resize>),
}

/// The state of the pointer on one canvas.
///
/// A gesture belongs to the session it began on: before showing another profile the
/// interface calls [`Pointer::release`] on the one it leaves. Called with another
/// session, or once that session has ended the gesture or begun a later one, the
/// gesture is dropped and the session is not touched.
#[derive(Debug)]
pub struct Pointer {
    surface: Surface,
    gesture: Option<Gesture>,
    /// The number the session gave to the gesture.
    number: Option<u64>,
}

impl Pointer {
    /// A pointer with no button down.
    pub fn new(surface: Surface) -> Self {
        Self {
            surface,
            gesture: None,
            number: None,
        }
    }

    /// Whether the session is still in the gesture this pointer began.
    fn holds(&self, session: &EditSession) -> bool {
        self.number.is_some() && session.gesture_number() == self.number
    }

    /// Whether items follow the pointer.
    pub fn dragging(&self) -> bool {
        self.gesture.is_some()
    }

    /// The pointer moved. After a change made meanwhile the items stay where they are;
    /// after Delete, undo or redo the gesture is over.
    pub fn moved(&mut self, session: &mut EditSession, stage: &Stage, to: Point, held: Modifiers) {
        if !self.holds(session) {
            self.gesture = None;
        }
        if !session.follows() {
            return;
        }
        match &mut self.gesture {
            Some(Gesture::Drag(drag)) => {
                drag.follow(session, to, held.shift, stage.step, stage.now);
            }
            Some(Gesture::Resize(resize)) => resize.follow(session, to, stage.now),
            None => {}
        }
    }

    /// The button was let go, or the capture of the mouse was lost.
    pub fn release(&mut self, session: &mut EditSession, stage: &Stage) {
        let held = self.holds(session);
        match self.gesture.take().filter(|_| held) {
            Some(Gesture::Drag(_)) => session.end_drag(stage.measure),
            Some(Gesture::Resize(_)) => session.finish_gesture(),
            None => {}
        }
    }

    /// The group a drag under way would enter, to be highlighted.
    pub fn drop_target(&self, session: &EditSession, stage: &Stage) -> Option<ItemId> {
        match &self.gesture {
            Some(Gesture::Drag(drag)) if drag.moved && self.holds(session) => {
                session.drop_target(stage.measure)
            }
            _ => None,
        }
    }
}
