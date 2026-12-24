//! Which changes of the monitors count for a drag, and where its release leaves the
//! window. The nearest tests are those of `rearranged.rs`, with one monitor going and one
//! window: that file has no room left for these.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{Call, MAIN, Rig, SIDE, id, monitor, profile, rect, rig};
use ip_model::Profile;
use ip_overlay::{OverlayEvent, Placed};

fn moved(events: &[OverlayEvent]) -> &Placed {
    let [OverlayEvent::Moved(placed)] = events else {
        panic!("{events:?}");
    };
    placed
}

fn device(placed: &Placed) -> Option<&str> {
    placed.target_window.as_ref()?.device_name.as_deref()
}

/// The window of the tests, pressed on the side monitor.
fn pressed() -> Rig {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.press(2070, 250);
    rig.heard.take();
    rig
}

#[test]
fn a_work_area_that_changed_unannounced_does_not_lose_a_place_above_the_edge() {
    let mut rig = pressed();
    rig.engine.desktop().monitors[0].work_area.height = 1040;
    rig.move_to(2080, 30, 10);
    rig.release(2080, 30, 20);
    let events = rig.heard.take();
    let placed = moved(&events);
    assert_eq!(device(placed), Some(SIDE));
    assert_eq!((placed.window_x, placed.window_y), (110, -20));
}

/// A second window resting while the first is dragged.
fn pressed_beside_a_resting_one() -> (Rig, Profile) {
    let mut rig = pressed();
    let mut second = profile();
    second.guid = id(2);
    rig.open(&second);
    rig.calls();
    rig.heard.take();
    (rig, second)
}

#[test]
fn a_change_of_work_area_dpi_or_name_marks_and_moves_no_window() {
    let (mut rig, second) = pressed_beside_a_resting_one();
    let side = &mut rig.engine.desktop().monitors[1];
    side.work_area.height = 984;
    side.dpi = 144;
    side.friendly_name = Some("other".to_owned());
    rig.engine.work_area_changed();
    assert_eq!(rig.calls(), []);
    // Listed again for an opening: the same.
    rig.engine.desktop().monitors[1].work_area.height = 944;
    rig.open(&second);
    assert_eq!(rig.calls(), [Call::Show(id(2))]);
    rig.release(2070, 250, 10);
    assert_eq!(rig.calls(), [Call::Release]);
    assert_eq!(rig.heard.take(), []);
}

#[test]
fn an_announcement_with_the_same_list_does_not_mark_the_dragged_window() {
    let (mut rig, _) = pressed_beside_a_resting_one();
    rig.engine.monitors_changed();
    assert_eq!(rig.calls(), [Call::Place(rect(2020, 200, 300, 150))]);
    rig.release(2070, 250, 10);
    assert_eq!(rig.calls(), [Call::Release]);
    assert_eq!(rig.heard.take(), []);
}

#[test]
fn a_window_moved_after_a_monitor_was_added_is_saved_above_the_edge() {
    let mut rig = pressed();
    rig.move_to(2080, 250, 10);
    let third = monitor("3", rect(-1280, 0, 1280, 1024));
    rig.engine.desktop().monitors.push(third);
    rig.engine.monitors_changed();
    rig.move_to(2080, 30, 20);
    rig.release(2080, 30, 30);
    let events = rig.heard.take();
    let placed = moved(&events);
    assert_eq!(device(placed), Some(SIDE));
    assert_eq!((placed.window_x, placed.window_y), (110, -20));
}

#[test]
fn a_window_not_moved_since_the_monitors_slid_saves_nothing() {
    let mut rig = rig();
    let third = monitor("3", rect(3200, 0, 1920, 1080));
    rig.engine.desktop().monitors.push(third);
    rig.open_drawn(&profile());
    rig.press(2070, 250);
    rig.move_to(2080, 250, 10);
    rig.heard.take();
    let monitors = &mut rig.engine.desktop().monitors;
    monitors.retain(|found| found.device_name != MAIN);
    monitors[0].bounds.x = 0;
    monitors[1].bounds.x = 1280;
    rig.engine.monitors_changed();
    rig.calls();
    rig.release(2080, 250, 20);
    let back = Call::Present(rect(100, 200, 300, 150), 1);
    assert_eq!(rig.calls(), [back, Call::Release]);
    assert_eq!(rig.heard.take(), []);
}

#[test]
fn a_list_replaced_for_another_window_still_counts_at_the_release() {
    let mut rig = rig();
    let mut strict = profile();
    strict.strict_window_matching = true;
    rig.open_drawn(&strict);
    let mut second = profile();
    second.guid = id(2);
    rig.open(&second);
    rig.press(2070, 250);
    rig.move_to(2080, 250, 10);
    rig.engine.desktop().monitors.pop();
    second.window_x = 5;
    rig.engine.update(second);
    rig.calls();
    rig.heard.take();
    rig.release(2080, 250, 20);
    assert_eq!(rig.calls(), [Call::Hide(id(1)), Call::Release]);
    assert_eq!(rig.heard.take(), [OverlayEvent::Hidden]);
}

/// The system may move windows by itself at a change of the displays; the original puts
/// them back at every one (`SystemEvents_DisplaySettingsChanged`).
#[test]
fn an_announcement_with_the_same_list_puts_a_resting_window_back() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.engine.monitors_changed();
    let back = Call::Present(rect(2020, 200, 300, 150), 1);
    assert_eq!(rig.calls(), [back]);
    assert_eq!(rig.heard.take(), []);
}
