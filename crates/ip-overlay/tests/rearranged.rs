//! The monitors changing while the user drags a window. The nearest tests are those of a
//! drag in `resize.rs`, which has no room left for these, and of the monitors in
//! `windows_life.rs`, where no button is down.

#![allow(clippy::unwrap_used)]

mod common;

use common::{Call, Rig, id, monitor, profile, rect, rig};
use ip_overlay::{Key, KeyEvent, Modifiers, OverlayEvent};
use ip_platform::Monitor;

/// The second monitor goes, and the system says so.
fn unplug(rig: &mut Rig) -> Monitor {
    let side = rig.engine.desktop().monitors.pop().unwrap();
    rig.engine.monitors_changed();
    side
}

#[test]
fn a_resize_goes_on_through_a_change_of_the_monitors() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2315, 345);
    rig.move_to(2365, 345, 10);
    rig.calls();
    let third = monitor("3", rect(-1280, 0, 1280, 1024));
    rig.engine.desktop().monitors.push(third);
    rig.engine.monitors_changed();
    assert_eq!(rig.calls(), []);
    rig.release(2365, 345, 20);
    let kept = Call::Present(rect(2020, 200, 350, 150), 1);
    assert_eq!(rig.calls(), [kept, Call::Release]);
    let (width, height) = (350, 150);
    assert_eq!(rig.heard.take(), [OverlayEvent::Resized { width, height }]);
}

#[test]
fn a_click_during_which_the_monitor_goes_saves_nothing() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2070, 250);
    rig.calls();
    rig.heard.take();
    unplug(&mut rig);
    assert_eq!(rig.calls(), []);
    rig.release(2070, 250, 10);
    let fallback = Call::Present(rect(100, 200, 300, 150), 1);
    assert_eq!(rig.calls(), [fallback, Call::Release]);
    assert_eq!(rig.heard.take(), []);
}

/// Where the pointer left it is on no monitor any more: saved, the window would be put
/// past the edge of the one that is left.
#[test]
fn a_window_not_moved_since_its_monitor_went_saves_no_position_there() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2070, 250);
    rig.move_to(2080, 250, 10);
    rig.heard.take();
    unplug(&mut rig);
    rig.calls();
    rig.release(2080, 250, 20);
    let fallback = Call::Present(rect(100, 200, 300, 150), 1);
    assert_eq!(rig.calls(), [fallback, Call::Release]);
    assert_eq!(rig.heard.take(), []);

    // Moved after the change, the pointer decides again, also above the top edge.
    rig.press(150, 250);
    rig.heard.take();
    rig.engine.monitors_changed();
    rig.move_to(150, 30, 30);
    rig.release(150, 30, 40);
    let events = rig.heard.take();
    let [OverlayEvent::Moved(placed)] = &events[..] else {
        panic!("{events:?}");
    };
    assert_eq!((placed.window_x, placed.window_y), (100, -20));
}

#[test]
fn escape_after_the_monitor_went_brings_the_window_back_in_sight() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2070, 250);
    rig.move_to(2080, 250, 10);
    unplug(&mut rig);
    rig.calls();
    let escape = KeyEvent {
        key: Key::Other(0x1B),
        pressed: true,
        modifiers: Modifiers::default(),
    };
    rig.engine.key(id(1), escape);
    assert_eq!(
        rig.calls().last(),
        Some(&Call::Present(rect(100, 200, 300, 150), 1))
    );
}

/// The original hides it too, then saves the nearest monitor at the release.
#[test]
fn a_strict_window_whose_monitor_goes_during_a_drag_keeps_that_monitor() {
    let mut rig = rig();
    let mut strict = profile();
    strict.strict_window_matching = true;
    rig.open_drawn(&strict);
    rig.press(2070, 250);
    rig.move_to(2080, 250, 10);
    rig.calls();
    rig.heard.take();
    let side = unplug(&mut rig);
    assert_eq!(rig.calls(), [Call::Hide(id(1))]);
    assert_eq!(rig.heard.take(), [OverlayEvent::Hidden]);
    rig.release(2080, 250, 20);
    assert_eq!(rig.calls(), [Call::Release]);
    assert_eq!(rig.heard.take(), []);

    rig.engine.desktop().monitors.push(side);
    rig.engine.monitors_changed();
    let back = [
        Call::Present(rect(2020, 200, 300, 150), 1),
        Call::Show(id(1)),
    ];
    assert_eq!(rig.calls(), back);
}
