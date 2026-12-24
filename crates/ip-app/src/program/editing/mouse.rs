//! `Window_MouseDown`, `Window_MouseMove` and `Window_MouseUp`.

use std::time::Instant;

use ip_editor::{Button, Measure, Modifiers, Point, Stage};
use ip_model::Guid;
use ip_overlay::{Button as Pressed, PointerAction, PointerEvent};
use ip_ui::AppState;

use super::Editing;

fn stage<'a>(state: &AppState, measure: Measure<'a>) -> Stage<'a> {
    Stage {
        measure,
        step: state.move_step,
        // The overlay has no handles: the window has its border.
        handle_reach: 0.0,
        now: Instant::now(),
    }
}

fn point((x, y): (i32, i32)) -> Point {
    Point::new(f64::from(x), f64::from(y))
}

fn held_down(event: &PointerEvent) -> Modifiers {
    Modifiers {
        shift: event.modifiers.shift(),
        extend: event.modifiers.extends(),
    }
}

impl Editing {
    /// The mouse on the window of `window`. `held` is a left press the window was kept
    /// still for.
    pub(in crate::program) fn mouse(
        &mut self,
        state: &mut AppState,
        measure: Measure<'_>,
        window: Guid,
        event: &PointerEvent,
        held: bool,
    ) {
        let at = (event.at.x, event.at.y);
        let edited = state.selected() == Some(window);
        match event.action {
            PointerAction::Down(Pressed::Middle) if edited => {
                self.press(state, measure, at, (Button::Middle, held_down(event)));
            }
            PointerAction::Down(Pressed::Left) if held && edited => {
                self.press(state, measure, at, (Button::Left, held_down(event)));
            }
            // A left press beside the selection, on any window, drops it.
            PointerAction::Down(Pressed::Left) => self.drop_selection(state, measure),
            PointerAction::Down(_) => {}
            PointerAction::Move => self.follow(state, measure, at, held_down(event)),
            // Any button let go ends the drag, and so does a mouse taken away.
            PointerAction::Up(_) | PointerAction::Lost => self.release(state, measure),
        }
    }

    fn press(
        &mut self,
        state: &mut AppState,
        measure: Measure<'_>,
        at: (i32, i32),
        (button, modifiers): (Button, Modifiers),
    ) {
        self.release(state, measure);
        let stage = stage(state, measure);
        let Some(guid) = state.selected() else {
            return;
        };
        let Some(session) = state.sessions.get_mut(&guid) else {
            return;
        };
        self.pointer
            .press(session, &stage, point(at), button, modifiers);
        if self.pointer.dragging() {
            (self.on, self.last) = (Some(guid), Some(at));
        }
    }

    fn drop_selection(&mut self, state: &mut AppState, measure: Measure<'_>) {
        self.release(state, measure);
        let selected = state.selected();
        if let Some(session) = selected.and_then(|guid| state.sessions.get_mut(&guid)) {
            session.deselect_visible();
        }
    }

    /// Only a movement moves: a press alone never snaps the item to the step.
    fn follow(
        &mut self,
        state: &mut AppState,
        measure: Measure<'_>,
        at: (i32, i32),
        modifiers: Modifiers,
    ) {
        if self.last == Some(at) {
            return;
        }
        let stage = stage(state, measure);
        let session = self.on.and_then(|guid| state.sessions.get_mut(&guid));
        if let Some(session) = session {
            self.pointer.moved(session, &stage, point(at), modifiers);
            self.last = Some(at);
        }
    }

    /// Ends the drag under way on the session it began on.
    fn release(&mut self, state: &mut AppState, measure: Measure<'_>) {
        self.last = None;
        let stage = stage(state, measure);
        let session = self
            .on
            .take()
            .and_then(|guid| state.sessions.get_mut(&guid));
        if let Some(session) = session {
            self.pointer.release(session, &stage);
        }
    }

    /// Ends a drag whose profile is not the edited one any more, or whose window is
    /// gone and will never tell that the button was let go.
    pub(super) fn settle(
        &mut self,
        state: &mut AppState,
        measure: Measure<'_>,
        shown: impl Fn(Guid) -> bool,
    ) {
        if self
            .on
            .is_some_and(|on| state.selected() != Some(on) || !shown(on))
        {
            self.release(state, measure);
        }
    }
}
