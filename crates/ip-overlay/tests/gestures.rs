//! Dragging a window, and what of it is offered to the program first.
//! The order of the rules is that of `Window_MouseDown` (`DisplayWindow.xaml.cs:874-954`).

#![allow(clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::{Call, SIDE, id, profile, rect, rig};
use ip_overlay::{
    Button, Key, KeyEvent, Modifiers, OverlayEvent, Placed, Point, PointerAction, PointerEvent,
};

fn moved_events(events: &[OverlayEvent]) -> Vec<&Placed> {
    let moved = events.iter().filter_map(|event| match event {
        OverlayEvent::Moved(placed) => Some(placed),
        _ => None,
    });
    moved.collect()
}

fn pointer(action: PointerAction, x: i32, y: i32) -> OverlayEvent {
    OverlayEvent::Pointer(PointerEvent {
        action,
        at: Point { x, y },
        modifiers: Modifiers::default(),
    })
}

#[test]
fn a_drag_moves_the_window_and_saves_its_monitor_at_the_release() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2070, 250);
    rig.move_to(570, 350, 10);
    rig.release(570, 350, 20);
    let expected = [
        Call::Capture(id(1)),
        Call::Place(rect(520, 300, 300, 150)),
        Call::Release,
    ];
    assert_eq!(rig.calls(), expected);
    let events = rig.heard.take();
    let placed = moved_events(&events);
    assert_eq!(placed.len(), 1);
    assert_eq!((placed[0].window_x, placed[0].window_y), (520, 300));
    let monitor = placed[0].target_window.as_ref().unwrap();
    assert_eq!((monitor.x, monitor.width, monitor.height), (0, 1920, 1080));
    assert_ne!(monitor.device_name.as_deref(), Some(SIDE));
    // The press is offered to the program; the drag of the window is not.
    let press = pointer(PointerAction::Down(Button::Left), 50, 50);
    assert_eq!(events[0], press);
    assert_eq!(events.len(), 2);
}

#[test]
fn a_click_that_moves_nothing_saves_nothing() {
    let mut rig = rig();
    let mut lost = profile();
    lost.target_window.as_mut().unwrap().device_name = Some("gone".to_owned());
    rig.engine.desktop().monitors.pop();
    rig.open_drawn(&lost);
    rig.press(150, 250);
    rig.release(150, 250, 10);
    // The original rebinds the profile here to the monitor it fell back to.
    assert!(moved_events(&rig.heard.take()).is_empty());
}

#[test]
fn a_press_the_program_takes_leaves_the_window_still_and_is_followed() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.heard.consume();
    rig.press(2070, 250);
    rig.move_to(2080, 260, 10);
    rig.release(2080, 260, 20);
    assert_eq!(rig.calls(), [Call::Capture(id(1)), Call::Release]);
    let expected = [
        pointer(PointerAction::Down(Button::Left), 50, 50),
        pointer(PointerAction::Move, 60, 60),
        pointer(PointerAction::Up(Button::Left), 60, 60),
    ];
    assert_eq!(rig.heard.take(), expected);
}

#[test]
fn a_profile_that_cannot_be_dragged_stays_where_it_is() {
    let mut rig = rig();
    let mut fixed = profile();
    fixed.drag = false;
    rig.open_drawn(&fixed);
    rig.press(2070, 250);
    rig.move_to(2090, 270, 10);
    rig.release(2090, 270, 20);
    assert_eq!(rig.calls(), [Call::Capture(id(1)), Call::Release]);
    assert!(moved_events(&rig.heard.take()).is_empty());
}

#[test]
fn a_lost_capture_ends_the_drag_and_keeps_where_it_got() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2070, 250);
    rig.move_to(2080, 250, 10);
    rig.engine.capture_lost(id(1), Duration::from_millis(20));
    let events = rig.heard.take();
    assert_eq!(moved_events(&events)[0].window_x, 110);
    rig.calls();
    rig.move_to(2200, 250, 30);
    assert_eq!(rig.calls(), []);
}

fn escape(pressed: bool) -> KeyEvent {
    KeyEvent {
        key: Key::from_virtual(0x1B),
        pressed,
        modifiers: Modifiers::default(),
    }
}

/// The modal loop of Windows, which the original uses (`DragMove`, `WindowChrome`), puts
/// the window back on Esc. Known behavior of Windows, not observed here.
#[test]
fn escape_gives_up_a_drag_and_saves_nothing() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2070, 250);
    rig.move_to(2170, 250, 10);
    rig.calls();
    rig.heard.take();
    rig.engine.key(id(1), escape(true));
    assert_eq!(rig.calls(), [Call::Place(rect(2020, 200, 300, 150))]);
    assert_eq!(rig.heard.take(), []);
    rig.move_to(2180, 250, 20);
    rig.release(2180, 250, 30);
    assert_eq!(rig.calls(), [Call::Release]);
    assert!(moved_events(&rig.heard.take()).is_empty());
    // Without a drag it is a key like the others.
    rig.engine.key(id(1), escape(true));
    assert_eq!(rig.heard.take(), [OverlayEvent::Key(escape(true))]);
}

#[test]
fn escape_gives_back_the_size_the_program_was_already_told() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2315, 345);
    rig.move_to(2365, 345, 10);
    rig.engine.tick(Duration::from_millis(400));
    let mut saved = profile();
    saved.width = 350;
    rig.engine.update(saved);
    rig.calls();
    rig.heard.take();
    rig.engine.key(id(1), escape(true));
    // Drawn at its old size, then again as the profile that arrived meanwhile is placed.
    let back = Call::Present(rect(2020, 200, 300, 150), 1);
    assert_eq!(rig.calls(), [back.clone(), back]);
    let told = OverlayEvent::Resized {
        width: 300,
        height: 150,
    };
    assert_eq!(rig.heard.take(), [told]);
    rig.release(2365, 345, 500);
    assert_eq!(rig.calls(), [Call::Release]);
    assert_eq!(rig.heard.take(), []);
}
