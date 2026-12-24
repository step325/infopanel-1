//! Opening a window that is open already, and a list of monitors that cannot be had.
//! The nearest test, `opening_twice_keeps_one_window_and_takes_the_new_source`, is in
//! `windows_life.rs`, which has no room left for these.

#![allow(clippy::unwrap_used)]

mod common;

use common::{Call, id, profile, rect, rig};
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
