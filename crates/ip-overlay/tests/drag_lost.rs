//! Where a release leaves a window when the monitors were rearranged under the drag: the
//! position that is lost, and the one that is not. The nearest tests are those of
//! `drag_monitors.rs` and `rearranged.rs`: the first has no room left, the second holds
//! the cases of one monitor going.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{Call, MAIN, Rig, id, monitor, profile, rect, rig};
use ip_model::Profile;
use ip_overlay::OverlayEvent;

/// A window of the tests, pressed on the side monitor and moved 10 pixels right.
fn dragged(profile: &Profile) -> Rig {
    let mut rig = rig();
    rig.open_drawn(profile);
    rig.press(2070, 250);
    rig.move_to(2080, 250, 10);
    rig.heard.take();
    rig
}

fn strict() -> Profile {
    let mut strict = profile();
    strict.strict_window_matching = true;
    strict
}

/// Releases at `x`, `y` and checks that nothing is saved and the window goes back to
/// `x` 100 or 2020, as its profile says.
fn released_saving_nothing(rig: &mut Rig, x: i32, y: i32, back: i32) {
    rig.calls();
    rig.release(x, y, 40);
    assert_eq!(rig.heard.take(), []);
    let placed = Call::Present(rect(back, 200, 300, 150), 1);
    assert_eq!(rig.calls(), [placed, Call::Release]);
}

#[test]
fn a_place_on_a_monitor_gone_unannounced_is_lost() {
    let mut rig = dragged(&profile());
    rig.engine.desktop().monitors.pop();
    released_saving_nothing(&mut rig, 2080, 250, 100);
}

#[test]
fn a_place_on_a_monitor_that_slid_away_is_lost() {
    let mut rig = dragged(&profile());
    let monitors = &mut rig.engine.desktop().monitors;
    monitors.retain(|found| found.device_name != MAIN);
    monitors[0].bounds.x = 0;
    released_saving_nothing(&mut rig, 2080, 250, 100);
}

#[test]
fn a_place_on_a_part_of_a_monitor_that_shrank_is_lost() {
    let mut rig = dragged(&profile());
    rig.move_to(3000, 900, 20);
    let side = &mut rig.engine.desktop().monitors[1];
    (side.bounds.width, side.bounds.height) = (800, 600);
    released_saving_nothing(&mut rig, 3000, 900, 2020);
}

#[test]
fn a_place_on_a_monitor_that_came_and_went_during_the_drag_is_lost() {
    let mut rig = dragged(&profile());
    let third = monitor("3", rect(-1280, 0, 1280, 1024));
    rig.engine.desktop().monitors.push(third);
    rig.engine.monitors_changed();
    rig.move_to(-1000, 250, 20);
    rig.engine.desktop().monitors.pop();
    released_saving_nothing(&mut rig, -1000, 250, 2020);
}

#[test]
fn a_strict_window_taken_to_a_monitor_that_stays_is_saved_there() {
    let mut rig = dragged(&strict());
    rig.move_to(550, 250, 20);
    rig.engine.desktop().monitors.pop();
    rig.calls();
    rig.release(550, 250, 30);
    let events = rig.heard.take();
    let [OverlayEvent::Moved(placed)] = &events[..] else {
        panic!("{events:?}");
    };
    let target = placed.target_window.as_ref().unwrap();
    assert_eq!(target.device_name.as_deref(), Some(MAIN));
    assert_eq!((placed.window_x, placed.window_y), (500, 200));
    let kept = Call::Present(rect(500, 200, 300, 150), 1);
    assert_eq!(rig.calls(), [kept, Call::Release]);
    assert!(rig.engine.needs_ticks());
}

#[test]
fn an_announcement_hides_a_strict_window_also_after_the_work_area_told() {
    let mut rig = dragged(&strict());
    rig.engine.desktop().monitors.pop();
    rig.calls();
    rig.engine.work_area_changed();
    assert_eq!(rig.calls(), []);
    rig.engine.monitors_changed();
    assert_eq!(rig.calls(), [Call::Hide(id(1))]);
    assert_eq!(rig.heard.take(), [OverlayEvent::Hidden]);
}

#[test]
fn an_announcement_hides_a_strict_window_also_after_another_window_listed() {
    let mut rig = dragged(&strict());
    let mut second = profile();
    second.guid = id(2);
    rig.open(&second);
    rig.engine.desktop().monitors.pop();
    second.window_x = 5;
    rig.engine.update(second);
    rig.calls();
    rig.heard.take();
    rig.engine.monitors_changed();
    let resting = Call::Place(rect(5, 200, 300, 150));
    assert_eq!(rig.calls(), [Call::Hide(id(1)), resting]);
    assert_eq!(rig.heard.take(), [OverlayEvent::Hidden]);
}

#[test]
fn the_same_monitors_in_another_order_are_not_rearranged() {
    let mut rig = dragged(&profile());
    rig.engine.desktop().monitors.reverse();
    rig.engine.monitors_changed();
    rig.release(2080, 250, 20);
    let events = rig.heard.take();
    assert!(matches!(events[..], [OverlayEvent::Moved(_)]), "{events:?}");
}
