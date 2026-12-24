//! What a press does on each of the two canvases.

use super::{Button, Gesture, Modifiers, Pointer, Pressed, Stage, Surface};
use crate::drag::Drag;
use crate::geometry::Point;
use crate::resize::Resize;
use crate::session::EditSession;

impl Pointer {
    /// A button was pressed. A gesture still under way, whose release was lost, is
    /// finished first.
    pub fn press(
        &mut self,
        session: &mut EditSession,
        stage: &Stage,
        at: Point,
        button: Button,
        held: Modifiers,
    ) -> Pressed {
        self.release(session, stage);
        match (self.surface, button) {
            (Surface::Overlay, Button::Middle) => choose(session, stage, at, held),
            (Surface::Overlay, Button::Left) => self.press_overlay(session, stage, at),
            (Surface::Canvas, Button::Left) => self.press_canvas(session, stage, at, held),
            (Surface::Canvas, Button::Middle) => Pressed::Nothing,
        }
    }

    /// Keeps the gesture the session has just begun.
    fn take(&mut self, session: &EditSession, gesture: Gesture) {
        self.number = session.gesture_number();
        self.gesture = Some(gesture);
    }

    fn drag(&mut self, session: &mut EditSession, at: Point) -> Pressed {
        let drag = Drag::begin(session, at);
        self.take(session, Gesture::Drag(drag));
        Pressed::Drag
    }

    /// The left button never chooses on the overlay: it drags the selection when
    /// pressed on it, and otherwise clears it and moves the window.
    fn press_overlay(&mut self, session: &mut EditSession, stage: &Stage, at: Point) -> Pressed {
        if session.on_selection(at, stage.measure) {
            return self.drag(session, at);
        }
        session.deselect_visible();
        if session.profile().drag {
            Pressed::MoveWindow
        } else {
            Pressed::Nothing
        }
    }

    fn press_canvas(
        &mut self,
        session: &mut EditSession,
        stage: &Stage,
        at: Point,
        held: Modifiers,
    ) -> Pressed {
        if !held.extend
            && let Some(handle) = session.handle_at(at, stage.handle_reach, stage.measure)
            && let Some(resize) = Resize::begin(session, handle, at, stage.measure)
        {
            self.take(session, Gesture::Resize(Box::new(resize)));
            return Pressed::Resize(handle);
        }
        let Some(hit) = session.item_at(at, stage.measure) else {
            if !held.extend {
                session.clear_selection();
            }
            return Pressed::Nothing;
        };
        if !session.is_selected(hit) {
            if held.extend {
                session.add_to_selection(hit);
            } else {
                session.select(hit);
            }
        } else if held.extend {
            session.toggle(hit);
            return Pressed::Selected;
        }
        self.drag(session, at)
    }
}

/// The middle button of the overlay: the topmost item, alone or added to the selection,
/// and nothing when pressed on nothing.
fn choose(session: &mut EditSession, stage: &Stage, at: Point, held: Modifiers) -> Pressed {
    let Some(hit) = session.item_at(at, stage.measure) else {
        session.clear_selection();
        return Pressed::Nothing;
    };
    if held.extend {
        session.add_to_selection(hit);
    } else {
        session.select(hit);
    }
    Pressed::Selected
}
