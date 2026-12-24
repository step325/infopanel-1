//! The mouse on the canvas, turned into the gestures of `ip_editor::Pointer`. A gesture
//! that began on the canvas is followed also outside it, until the button is let go.

use std::time::Instant;

use eframe::egui::{Pos2, Response, Ui};
use ip_editor::{Button, Modifiers, MoveStep, Point, Stage};
use ip_model::{DisplayItem, Guid};

use crate::pages::Screen;

/// Half a handle on the screen, in points.
const HANDLE: f32 = 6.0;

/// What the pointer did in this round.
#[derive(Clone, Copy)]
struct Mouse {
    at: Option<Pos2>,
    pressed: bool,
    down: bool,
    held: Modifiers,
}

fn mouse(ui: &Ui) -> Mouse {
    ui.input(|input| {
        let keys = input.modifiers;
        Mouse {
            at: input.pointer.latest_pos(),
            pressed: input.pointer.primary_pressed(),
            down: input.pointer.primary_down(),
            held: Modifiers {
                shift: keys.shift,
                extend: keys.shift || keys.command,
            },
        }
    })
}

/// Hands one round of the pointer to the editor.
pub(super) fn forward(
    ui: &Ui,
    screen: &mut Screen<'_>,
    response: &Response,
    guid: Guid,
    zoom: f32,
) {
    let mouse = mouse(ui);
    let Screen {
        state,
        view,
        backend,
    } = screen;
    let Some(session) = state.sessions.get_mut(&guid) else {
        return;
    };
    let profile = session.profile().clone();
    let measure = |item: &DisplayItem| backend.measure(&profile, item);
    let design = &mut view.design;
    let stage = Stage {
        measure: &measure,
        step: state.move_step,
        handle_reach: f64::from(HANDLE / zoom),
        now: Instant::now(),
    };
    let origin = response.rect.min;
    let point = |at: Pos2| {
        let inside = (at - origin) / zoom;
        Point::new(f64::from(inside.x), f64::from(inside.y))
    };
    let canvas = &mut design.pointer;
    let started = mouse.pressed && response.contains_pointer();
    if let Some(at) = mouse.at.filter(|_| started) {
        let pointer = &mut canvas.pointer;
        pointer.press(session, &stage, point(at), Button::Left, mouse.held);
        (canvas.on, canvas.last) = (Some(guid), Some(at));
    } else if let Some(at) = mouse.at.filter(|at| Some(*at) != canvas.last)
        && canvas.pointer.dragging()
    {
        // Only a movement moves: a press alone never snaps the item to the step.
        canvas.pointer.moved(session, &stage, point(at), mouse.held);
        canvas.last = Some(at);
    }
    if !mouse.down && canvas.pointer.dragging() {
        canvas.pointer.release(session, &stage);
        canvas.on = None;
    }
}

/// Ends the gesture under way on the session it began on, before another is shown.
pub(crate) fn release(screen: &mut Screen<'_>) {
    let Screen {
        state,
        view,
        backend,
    } = screen;
    let canvas = &mut view.design.pointer;
    let Some(session) = canvas.on.take().and_then(|on| state.sessions.get_mut(&on)) else {
        return;
    };
    let profile = session.profile().clone();
    let measure = |item: &DisplayItem| backend.measure(&profile, item);
    let stage = Stage {
        measure: &measure,
        step: MoveStep::default(),
        handle_reach: 0.0,
        now: Instant::now(),
    };
    canvas.pointer.release(session, &stage);
}
