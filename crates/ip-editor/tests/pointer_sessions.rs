//! A gesture belongs to the session it began on, and nothing else joins its step. The
//! interface keeps one session for each profile; the Windows program has no undo of a
//! drag to compare with.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use std::time::Instant;

use common::{dump, id, item, items, measure, point, profile, select, session, tree};
use ip_editor::{
    Arrow, Button, EditSession, Modifiers, MoveStep, Pointer, Pressed, Stage, Surface, base_mut,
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
    assert_eq!(pointer.drop_target(&second), None);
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

/// A choice of ours, so that the pointer does not overwrite what a panel has written.
#[test]
fn an_edit_from_a_panel_stops_the_items_but_not_the_rule_of_the_groups() {
    let mut first = session("a@0,0 G[b@20,0]");
    let mut pointer = holding(&mut first);
    let a = id(&first, "a");
    first.update_item(a, Instant::now(), |item| {
        base_mut(item).into_iter().for_each(|base| base.y = 7);
    });
    let after = dump(&first);
    let held = Modifiers::default();
    pointer.moved(&mut first, &stage(), point("85", "85"), held);
    assert_eq!(dump(&first), after, "the items follow no more");
    pointer.release(&mut first, &stage());
    assert_eq!(tree(&first), "G[b@20,0 a@20,7]");
    // The group is entered in the step of what stopped the drag.
    assert!(first.undo());
    assert_eq!(tree(&first), "a@20,0 G[b@20,0]");
    assert!(first.undo());
    assert_eq!(tree(&first), "a G[b@20,0]");
    assert!(!first.can_undo());
}

#[test]
fn an_item_added_during_a_drag_changes_no_group() {
    let mut first = session("a@0,0 G[b@20,0]");
    let mut pointer = holding(&mut first);
    first.add_item(item("n@20,0", false));
    pointer.release(&mut first, &stage());
    assert_eq!(tree(&first), "a@20,0 G[b@20,0] n@20,0");
    // The remembered group can be removed before the release: there is none to enter.
    let mut second = session("a@0,0 G[b@20,0] n@50,50");
    let mut pointer = holding(&mut second);
    let group = id(&second, "G");
    second.delete_item(group);
    assert_eq!(pointer.drop_target(&second), None);
    pointer.release(&mut second, &stage());
    assert_eq!(tree(&second), "a@20,0 n@50,50");
}

#[test]
fn an_edit_during_a_resize_is_not_overwritten_by_it() {
    let mut first = session("a@0,0");
    select(&mut first, "a");
    let mut pointer = Pointer::new(Surface::Canvas);
    let (from, held) = (point("10", "10"), Modifiers::default());
    let pressed = pointer.press(&mut first, &stage(), from, Button::Left, held);
    assert!(matches!(pressed, Pressed::Resize(_)));
    pointer.moved(&mut first, &stage(), point("20", "20"), held);
    let a = id(&first, "a");
    first.set_hidden(a, true, Instant::now());
    let after = first.items();
    pointer.moved(&mut first, &stage(), point("40", "40"), held);
    pointer.release(&mut first, &stage());
    assert_eq!(first.items(), after);
    // An arrow is not such an edit: as in a drag, the next movement overwrites it.
    let mut second = session("a@0,0");
    select(&mut second, "a");
    pointer.press(&mut second, &stage(), from, Button::Left, held);
    pointer.moved(&mut second, &stage(), point("20", "20"), held);
    let resized = second.items();
    second.nudge(Arrow::Down, MoveStep::default(), Instant::now());
    pointer.moved(&mut second, &stage(), point("20", "20"), held);
    assert_eq!(second.items(), resized);
}

/// The canvas inside the editor and the overlay work on the same session. The canvas
/// loses its release, and its gesture must not come back with the one of the overlay.
#[test]
fn a_finished_gesture_does_not_come_back_with_a_later_one_on_the_same_session() {
    let arrows: [Edit; 2] = [
        |_| {},
        |session| session.nudge(Arrow::Down, MoveStep::default(), Instant::now()),
    ];
    for arrow in arrows {
        let mut first = session("a@0,0 b@40,0");
        let mut canvas = holding(&mut first);
        arrow(&mut first);
        select(&mut first, "a,b");
        let mut overlay = Pointer::new(Surface::Overlay);
        let (from, held) = (point("25", "8"), Modifiers::default());
        let pressed = overlay.press(&mut first, &stage(), from, Button::Left, held);
        assert_eq!(pressed, Pressed::Drag);
        overlay.moved(&mut first, &stage(), point("45", "8"), held);
        let after = dump(&first);
        canvas.moved(&mut first, &stage(), point("85", "85"), held);
        assert_eq!(canvas.drop_target(&first), None);
        canvas.release(&mut first, &stage());
        assert_eq!(dump(&first), after, "the gesture of the canvas is over");
        overlay.moved(&mut first, &stage(), point("65", "8"), held);
        assert_ne!(dump(&first), after, "the overlay still drags");
        overlay.release(&mut first, &stage());
    }
}
