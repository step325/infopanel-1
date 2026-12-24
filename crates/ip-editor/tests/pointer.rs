//! The internal canvas, which the Windows program does not have (the rules of choosing
//! are those of the Linux port, the movement is that of the overlay), and what the two
//! surfaces do around a gesture.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Instant;

use common::{dump, id, measure, point, select, session};
use ip_editor::{
    Button, EditKey, EditSession, Modifiers, MoveStep, Pointer, Pressed, Stage, Surface,
};

fn stage() -> Stage<'static> {
    Stage {
        measure: &measure,
        step: MoveStep::default(),
        handle_reach: 2.0,
        now: Instant::now(),
    }
}

fn press(
    pointer: &mut Pointer,
    session: &mut EditSession,
    at: (&str, &str),
    extend: bool,
) -> Pressed {
    let modifiers = Modifiers {
        extend,
        ..Modifiers::default()
    };
    let at = point(at.0, at.1);
    pointer.press(session, &stage(), at, Button::Left, modifiers)
}

fn drag(pointer: &mut Pointer, session: &mut EditSession, to: (&str, &str)) {
    let at = point(to.0, to.1);
    pointer.moved(session, &stage(), at, Modifiers::default());
}

#[test]
fn a_left_click_takes_the_topmost_item_and_drags_it() {
    let mut session = session("a@0,0 b@5,5");
    let mut pointer = Pointer::new(Surface::Canvas);
    assert_eq!(
        press(&mut pointer, &mut session, ("7", "7"), false),
        Pressed::Drag
    );
    drag(&mut pointer, &mut session, ("27", "7"));
    pointer.release(&mut session, &stage());
    assert_eq!(dump(&session), "a b*@25,5");
    assert!(session.undo());
    assert_eq!(dump(&session), "a b*@5,5");
    assert!(!session.can_undo(), "a drag is one step");
}

#[test]
fn a_selection_of_several_moves_together_and_ctrl_toggles() {
    let mut session = session("a@0,0 b@20,0 c@40,0");
    let mut pointer = Pointer::new(Surface::Canvas);
    press(&mut pointer, &mut session, ("5", "5"), false);
    pointer.release(&mut session, &stage());
    press(&mut pointer, &mut session, ("25", "5"), true);
    drag(&mut pointer, &mut session, ("25", "25"));
    pointer.release(&mut session, &stage());
    assert_eq!(dump(&session), "a*@0,20 b*@20,20 c@40,0");
    // A plain press on a selected item keeps the others.
    assert_eq!(
        press(&mut pointer, &mut session, ("5", "25"), false),
        Pressed::Drag
    );
    pointer.release(&mut session, &stage());
    assert_eq!(dump(&session), "a*@0,20 b*@20,20 c@40,0");
    // Ctrl on a selected item takes it away and drags nothing.
    assert_eq!(
        press(&mut pointer, &mut session, ("5", "25"), true),
        Pressed::Selected
    );
    assert_eq!(dump(&session), "a@0,20 b*@20,20 c@40,0");
    assert!(!pointer.dragging());
}

#[test]
fn a_click_on_nothing_clears_and_a_locked_item_does_not_move() {
    let mut session = session("a!@0,0 b@20,0");
    let mut pointer = Pointer::new(Surface::Canvas);
    assert_eq!(
        press(&mut pointer, &mut session, ("5", "5"), false),
        Pressed::Drag
    );
    drag(&mut pointer, &mut session, ("55", "55"));
    pointer.release(&mut session, &stage());
    assert_eq!(dump(&session), "a!* b@20,0");
    assert!(!session.can_undo());
    assert_eq!(
        press(&mut pointer, &mut session, ("90", "90"), false),
        Pressed::Nothing
    );
    assert_eq!(dump(&session), "a! b@20,0");
}

#[test]
fn the_middle_button_does_nothing_on_the_canvas() {
    let mut session = session("a@0,0");
    let mut pointer = Pointer::new(Surface::Canvas);
    let at = point("5", "5");
    let pressed = pointer.press(
        &mut session,
        &stage(),
        at,
        Button::Middle,
        Modifiers::default(),
    );
    assert_eq!((pressed, dump(&session).as_str()), (Pressed::Nothing, "a"));
}

#[test]
fn a_drag_shows_the_group_it_would_enter_and_enters_it_on_release() {
    let mut session = session("a@0,0 G[b@100,0 c@120,0]");
    let group = id(&session, "G");
    let mut pointer = Pointer::new(Surface::Canvas);
    press(&mut pointer, &mut session, ("5", "5"), false);
    drag(&mut pointer, &mut session, ("110", "5"));
    assert_eq!(pointer.drop_target(&session), Some(group));
    // The arrows take the item off the group, which stays the one of the last movement.
    for _ in 0..4 {
        session.key(EditKey::Down, MoveStep::default(), Instant::now());
    }
    assert_eq!(pointer.drop_target(&session), Some(group));
    pointer.release(&mut session, &stage());
    assert_eq!(dump(&session), "G[b@100,0 c@120,0 a*@105,20]");
    assert_eq!(pointer.drop_target(&session), None);
    // DEDUCED: the oracle observes no undo. The gesture, arrows included, is one step.
    assert!(session.undo());
    assert_eq!(dump(&session), "a* G[b@100,0 c@120,0]");
    assert!(!session.can_undo());
}

#[test]
fn delete_or_undo_during_a_drag_ends_it() {
    for key in [EditKey::Delete, EditKey::Undo] {
        let mut session = session("a@0,0 b@20,0");
        let mut pointer = Pointer::new(Surface::Canvas);
        press(&mut pointer, &mut session, ("5", "5"), false);
        drag(&mut pointer, &mut session, ("5", "45"));
        session.key(key, MoveStep::default(), Instant::now());
        let after = dump(&session);
        drag(&mut pointer, &mut session, ("85", "85"));
        assert_eq!(dump(&session), after, "{key:?}");
        assert!(!pointer.dragging());
        // Later changes are steps of their own again.
        select(&mut session, "b");
        session.nudge(ip_editor::Arrow::Down, MoveStep::default(), Instant::now());
        assert!(session.undo());
        assert_eq!(dump(&session).replace('*', ""), after.replace('*', ""));
    }
}

#[test]
fn undo_and_redo_are_keys_too() {
    let mut session = session("a@0,0");
    select(&mut session, "a");
    let (step, now) = (MoveStep::default(), Instant::now());
    session.key(EditKey::Right, step, now);
    session.key(EditKey::Undo, step, now);
    assert_eq!(dump(&session), "a*");
    session.key(EditKey::Redo, step, now);
    assert_eq!(dump(&session), "a*@5,0");
}

#[test]
fn a_press_after_a_lost_release_starts_over() {
    let mut session = session("a@0,0 b@40,0");
    let mut pointer = Pointer::new(Surface::Canvas);
    press(&mut pointer, &mut session, ("5", "5"), false);
    drag(&mut pointer, &mut session, ("5", "25"));
    press(&mut pointer, &mut session, ("45", "5"), false);
    drag(&mut pointer, &mut session, ("45", "25"));
    pointer.release(&mut session, &stage());
    assert_eq!(dump(&session), "a@0,20 b*@40,20");
    assert!(session.undo());
    assert_eq!(dump(&session).replace('*', ""), "a@0,20 b@40,0");
}
