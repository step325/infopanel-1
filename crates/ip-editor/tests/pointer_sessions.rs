//! A gesture belongs to the session it began on, and nothing else joins its step. The
//! interface keeps one session for each profile; the Windows program has no undo of a
//! drag to compare with.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Instant;

use common::{dump, id, item, items, measure, point, profile, session, tree};
use ip_editor::{
    Arrow, Button, EditSession, Modifiers, MoveStep, Pointer, Stage, Surface, base_mut,
};
use ip_model::{Guid, Profile};

fn stage() -> Stage<'static> {
    Stage {
        measure: &measure,
        step: MoveStep::default(),
        handle_reach: 2.0,
        now: Instant::now(),
    }
}

/// A pointer that has dragged `a` to 20,0 and still holds the button.
fn holding(session: &mut EditSession) -> Pointer {
    let mut pointer = Pointer::new(Surface::Canvas);
    let held = Modifiers::default();
    let from = point("5", "5");
    pointer.press(session, &stage(), from, Button::Left, held);
    pointer.moved(session, &stage(), point("25", "5"), held);
    pointer
}

fn other() -> EditSession {
    let second = Profile {
        guid: Guid::from_bytes([9; 16]),
        ..profile()
    };
    EditSession::new(second, items("x@0,0 y@40,0"))
}

#[test]
fn a_pointer_leaves_alone_a_session_the_gesture_did_not_begin_on() {
    let (mut first, mut second) = (session("a@0,0"), other());
    let mut pointer = holding(&mut first);
    // The other canvas is dragging on the second session: its gesture is not ours.
    let mut own = holding(&mut second);
    assert_eq!(pointer.drop_target(&second, &stage()), None);
    let before = dump(&second);
    let held = Modifiers::default();
    pointer.moved(&mut second, &stage(), point("85", "85"), held);
    pointer.release(&mut second, &stage());
    assert_eq!(dump(&second), before);
    assert!(!pointer.dragging());
    own.moved(&mut second, &stage(), point("45", "5"), held);
    assert_eq!(dump(&second), "x*@40,0 y@40,0", "still dragging");
}

#[test]
fn a_change_after_a_gesture_left_open_is_a_step_of_its_own() {
    let mut first = session("a@0,0 b@40,0");
    let mut pointer = holding(&mut first);
    pointer.release(&mut other(), &stage());
    for name in ["n1", "n2", "n3"] {
        first.add_item(item(name, false));
    }
    let states = [
        "a@20,0 b@40,0 n1 n2",
        "a@20,0 b@40,0 n1",
        "a@20,0 b@40,0",
        "a b@40,0",
    ];
    for expected in states {
        assert!(first.undo());
        assert_eq!(tree(&first), expected);
    }
    assert!(!first.can_undo());
}

type Edit = fn(&mut EditSession);

#[test]
fn an_edit_or_an_arrow_ends_the_drag_under_way() {
    let edits: [Edit; 2] = [
        |session| {
            let a = id(session, "a");
            session.update_item(a, Instant::now(), |item| {
                base_mut(item).into_iter().for_each(|base| base.y = 7);
            });
        },
        |session| session.nudge(Arrow::Down, MoveStep::default(), Instant::now()),
    ];
    for edit in edits {
        let mut first = session("a@0,0");
        let mut pointer = holding(&mut first);
        edit(&mut first);
        let after = dump(&first);
        let held = Modifiers::default();
        pointer.moved(&mut first, &stage(), point("85", "85"), held);
        assert_eq!(dump(&first), after, "the drag is over");
        assert!(first.undo());
        assert_eq!(tree(&first), "a@20,0");
        assert!(first.undo());
        assert_eq!(tree(&first), "a");
    }
}
