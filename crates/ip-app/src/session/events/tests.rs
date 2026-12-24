use ip_editor::Bounds;
use ip_model::Guid;
use ip_overlay::{Button, Listener, Modifiers, OverlayEvent, Point};
use ip_overlay::{PointerAction, PointerEvent, Response};

use super::{Event, Forward};
use crate::session::Grip;

fn mouse(action: PointerAction, x: i32) -> OverlayEvent {
    OverlayEvent::Pointer(PointerEvent {
        action,
        at: Point { x, y: 5 },
        modifiers: Modifiers::default(),
    })
}

/// The answer to each event, then what the program was told and whether it was held.
#[test]
fn a_left_press_on_a_selected_element_keeps_the_window_and_tells_the_movements() {
    let (mail, inbox) = crate::mailbox();
    let grip = Grip::default();
    let profile = Guid::default();
    let mut forward = Forward::new(mail, grip.clone());
    let mut tell = |action, x| {
        let answer = forward.event(profile, &mouse(action, x));
        let told: Vec<bool> = inbox
            .events
            .try_iter()
            .map(|event| matches!(event, Event::Overlay { held: true, .. }))
            .collect();
        (answer, told)
    };
    let down = PointerAction::Down(Button::Left);
    let up = PointerAction::Up(Button::Left);
    // Nothing is selected: the window moves, and a passing pointer is not told.
    assert_eq!(tell(down, 5), (Response::Pass, vec![false]));
    assert_eq!(tell(PointerAction::Move, 6), (Response::Pass, vec![]));
    grip.set(Some((
        profile,
        vec![(Bounds::new(0.0, 0.0, 10.0, 10.0), 0)],
    )));
    assert_eq!(tell(down, 20), (Response::Pass, vec![false]));
    assert_eq!(tell(down, 5), (Response::Consumed, vec![true]));
    assert_eq!(tell(PointerAction::Move, 30), (Response::Pass, vec![false]));
    assert_eq!(tell(up, 30), (Response::Pass, vec![false]));
    assert_eq!(tell(PointerAction::Move, 31), (Response::Pass, vec![]));
}

#[test]
fn a_grip_is_of_one_window() {
    let grip = Grip::default();
    let profile = Guid::default();
    let other = Guid::from_bytes([1; 16]);
    grip.set(Some((
        profile,
        vec![(Bounds::new(0.0, 0.0, 10.0, 10.0), 0)],
    )));
    let at = Point { x: 5, y: 5 };
    assert!(grip.holds(profile, at) && !grip.holds(other, at));
}
