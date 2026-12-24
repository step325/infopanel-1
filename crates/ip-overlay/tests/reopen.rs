//! Opening a window that is open already, and a list of monitors that is out of date or
//! cannot be had. The nearest test, `opening_twice_keeps_one_window_and_takes_the_new_source`,
//! is in `windows_life.rs`, which has no room left for these.

#![allow(clippy::unwrap_used)]

mod common;

use common::{Call, Rig, SIDE, id, profile, rect, rig};
use ip_model::Profile;
use ip_overlay::OverlayEvent;

/// The original always shows the window again (`DisplayWindowManager.cs:76-81`).
#[test]
fn opening_again_shows_a_window_that_was_waiting_for_its_monitor() {
    let mut rig = rig();
    let mut strict = profile();
    strict.strict_window_matching = true;
    let side = rig.engine.desktop().monitors.pop().unwrap();
    rig.open(&strict);
    rig.calls();
    rig.heard.take();
    // Back, and no message of the system said so.
    rig.engine.desktop().monitors.push(side);
    rig.open(&strict);
    let expected = [Call::Place(rect(2020, 200, 300, 150)), Call::Show(id(1))];
    assert_eq!(rig.calls(), expected);
    assert_eq!(rig.heard.take(), [OverlayEvent::Shown]);
    assert!(rig.engine.needs_ticks());
}

#[test]
fn a_list_of_monitors_that_cannot_be_had_is_reported_and_asked_again() {
    let mut rig = rig();
    rig.engine.desktop().refuse_monitors = true;
    rig.open(&profile());
    let events = rig.heard.take();
    assert!(
        matches!(events[..], [OverlayEvent::Failed(_), OverlayEvent::Hidden]),
        "{events:?}"
    );
    rig.calls();
    rig.engine.desktop().refuse_monitors = false;
    rig.open(&profile());
    let expected = [Call::Place(rect(2020, 200, 300, 150)), Call::Show(id(1))];
    assert_eq!(rig.calls(), expected);
    assert_eq!(rig.heard.take(), [OverlayEvent::Shown]);

    // At a change of the monitors the windows stay where they are, and hear of it.
    rig.engine.desktop().refuse_monitors = true;
    rig.engine.monitors_changed();
    assert!(matches!(rig.heard.take()[..], [OverlayEvent::Failed(_)]));
    assert!(rig.engine.needs_ticks());
}

/// The profile of the tests, at the corner of the second monitor.
fn cornered() -> Profile {
    let mut moved = profile();
    (moved.window_x, moved.window_y) = (0, 0);
    moved
}

/// Opened with the first monitor alone; the second comes with no message of the system.
fn opened_before_the_second_monitor(strict: bool) -> Rig {
    let mut rig = rig();
    let side = rig.engine.desktop().monitors.pop().unwrap();
    let mut saved = profile();
    saved.strict_window_matching = strict;
    rig.open_drawn(&saved);
    rig.engine.desktop().monitors.push(side);
    rig
}

/// The original lists the monitors at every change of the placement
/// (`DisplayWindow.xaml.cs:838-840`).
#[test]
fn a_new_place_is_taken_with_the_monitors_there_are_now() {
    let mut rig = opened_before_the_second_monitor(false);
    rig.engine.update(cornered());
    assert_eq!(rig.calls(), [Call::Present(rect(1920, 0, 300, 150), 1)]);

    let mut rig = opened_before_the_second_monitor(true);
    let mut strict = cornered();
    strict.strict_window_matching = true;
    rig.engine.update(strict);
    // Never shown, it has no picture yet.
    let expected = [Call::Place(rect(1920, 0, 300, 150)), Call::Show(id(1))];
    assert_eq!(rig.calls(), expected);
    assert_eq!(rig.heard.take(), [OverlayEvent::Shown]);
}

#[test]
fn a_change_of_the_profile_asks_again_for_a_list_that_could_not_be_had() {
    let mut rig = rig();
    rig.engine.desktop().refuse_monitors = true;
    rig.open(&profile());
    rig.calls();
    rig.heard.take();
    let mut moved = profile();
    moved.window_x = 7;
    rig.engine.update(moved.clone());
    let events = rig.heard.take();
    assert!(
        matches!(events[..], [OverlayEvent::Failed(_)]),
        "{events:?}"
    );
    rig.engine.desktop().refuse_monitors = false;
    rig.engine.update(moved);
    let expected = [Call::Place(rect(1927, 200, 300, 150)), Call::Show(id(1))];
    assert_eq!(rig.calls(), expected);
    assert_eq!(rig.heard.take(), [OverlayEvent::Shown]);
}

#[test]
fn a_window_left_on_a_monitor_not_yet_listed_saves_that_monitor() {
    let mut rig = opened_before_the_second_monitor(false);
    rig.press(150, 250);
    rig.heard.take();
    rig.move_to(2070, 250, 10);
    rig.release(2070, 250, 20);
    let events = rig.heard.take();
    let [OverlayEvent::Moved(placed)] = &events[..] else {
        panic!("{events:?}");
    };
    let target = placed.target_window.as_ref().unwrap();
    assert_eq!(target.device_name.as_deref(), Some(SIDE));
    assert_eq!((placed.window_x, placed.window_y), (100, 200));
}

#[test]
fn a_strict_window_let_go_after_its_monitor_left_unannounced_keeps_it() {
    let mut rig = rig();
    let mut strict = profile();
    strict.strict_window_matching = true;
    rig.open_drawn(&strict);
    rig.press(2070, 250);
    rig.move_to(2080, 250, 10);
    rig.engine.desktop().monitors.pop();
    rig.calls();
    rig.heard.take();
    rig.release(2080, 250, 20);
    assert_eq!(rig.calls(), [Call::Hide(id(1)), Call::Release]);
    assert_eq!(rig.heard.take(), [OverlayEvent::Hidden]);
}
