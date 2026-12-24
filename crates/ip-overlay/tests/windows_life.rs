//! Opening, monitors, updates and closing, on a made up desktop.
//! The rules of the monitor are those of `ip-platform`, checked there against the C#.

#![allow(clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::{Call, MAIN, SIDE, id, monitor, profile, rect, rig};
use ip_model::Profile;
use ip_overlay::{Command, OverlayEvent};

fn tick(rig: &mut common::Rig) {
    rig.engine.tick(Duration::ZERO);
}

#[test]
fn a_window_opens_hidden_is_placed_on_its_monitor_and_then_shown() {
    let mut rig = rig();
    let mut wanted = profile();
    wanted.topmost = true;
    rig.open(&wanted);
    let calls = rig.calls();
    let expected = [
        Call::Create(id(1), true),
        Call::Place(rect(2020, 200, 300, 150)),
        Call::Show(id(1)),
    ];
    assert_eq!(calls, expected);
    assert_eq!(rig.heard.take(), [OverlayEvent::Shown]);
    assert!(rig.engine.needs_ticks());
}

#[test]
fn a_strict_profile_without_its_monitor_waits_hidden_and_comes_back_with_it() {
    let mut rig = rig();
    let mut wanted = profile();
    wanted.strict_window_matching = true;
    let side = rig.engine.desktop().monitors.pop().unwrap();
    rig.open(&wanted);
    assert_eq!(rig.calls(), [Call::Create(id(1), false)]);
    assert_eq!(rig.heard.take(), [OverlayEvent::Hidden]);
    assert!(!rig.engine.needs_ticks());

    // The defect of the original: found again, it was moved but never shown.
    rig.engine.desktop().monitors.push(side);
    rig.engine.monitors_changed();
    let expected = [Call::Place(rect(2020, 200, 300, 150)), Call::Show(id(1))];
    assert_eq!(rig.calls(), expected);
    assert_eq!(rig.heard.take(), [OverlayEvent::Shown]);
}

#[test]
fn a_monitor_that_goes_hides_a_strict_window_and_moves_a_loose_one() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.engine.desktop().monitors.pop();
    rig.engine.monitors_changed();
    // Loose: to the first monitor the system lists, shown still.
    assert_eq!(rig.calls(), [Call::Present(rect(100, 200, 300, 150), 1)]);
    assert_eq!(rig.heard.take(), []);

    let mut strict = profile();
    strict.strict_window_matching = true;
    rig.engine.update(strict);
    assert_eq!(rig.calls(), [Call::Hide(id(1))]);
    assert_eq!(rig.heard.take(), [OverlayEvent::Hidden]);
}

#[test]
fn the_window_follows_its_monitor_when_that_one_moves() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.engine.desktop().monitors[1] = monitor(SIDE, rect(-1280, 0, 1280, 1024));
    rig.engine.monitors_changed();
    assert_eq!(rig.calls(), [Call::Present(rect(-1180, 200, 300, 150), 1)]);
}

#[test]
fn an_update_moves_the_window_only_when_its_placement_changed() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    let mut changed = profile();
    changed.name = "another".to_owned();
    rig.engine.update(changed.clone());
    assert_eq!(rig.calls(), []);

    changed.window_x = 10;
    rig.engine.update(changed.clone());
    assert_eq!(rig.calls(), [Call::Present(rect(1930, 200, 300, 150), 1)]);

    changed.width = 400;
    changed.topmost = true;
    rig.engine.update(changed);
    let expected = [
        Call::Topmost(id(1), true),
        Call::Present(rect(1930, 200, 400, 150), 1),
    ];
    assert_eq!(rig.calls(), expected);
}

#[test]
fn sizes_outside_what_a_window_can_be_are_brought_within() {
    let mut rig = rig();
    let mut wild = profile();
    (wild.width, wild.height) = (-5, 1_000_000);
    rig.open(&wild);
    assert_eq!(rig.calls()[1], Call::Place(rect(2020, 200, 1, 10_000)));
}

#[test]
fn a_window_that_cannot_be_made_is_reported_and_not_kept() {
    let mut rig = rig();
    rig.engine.desktop().refuse_windows = true;
    rig.open(&profile());
    assert!(matches!(rig.heard.take()[..], [OverlayEvent::Failed(_)]));
    assert!(!rig.engine.is_open(id(1)));
}

#[test]
fn opening_twice_keeps_one_window_and_takes_the_new_source() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.frames = common::Frames::default();
    rig.frames.publish(7);
    rig.open(&profile());
    tick(&mut rig);
    let drawn = Call::Present(rect(2020, 200, 300, 150), 7);
    assert_eq!(rig.calls(), [Call::Show(id(1)), drawn]);
}

#[test]
fn closing_removes_the_window_and_quit_removes_them_all() {
    let mut rig = rig();
    let second = Profile {
        guid: id(2),
        ..profile()
    };
    rig.open(&profile());
    rig.open(&second);
    rig.calls();
    let (reply, answered) = std::sync::mpsc::channel();
    assert!(rig.engine.apply(Command::Ping(reply)));
    assert_eq!(answered.try_recv(), Ok(()), "the engine answers a ping");
    assert!(rig.engine.apply(Command::Close(id(1))));
    assert_eq!(rig.calls(), [Call::Destroy(id(1))]);
    assert!(!rig.engine.apply(Command::Quit));
    assert_eq!(rig.calls(), [Call::Destroy(id(2))]);
    assert!(!rig.engine.needs_ticks());
}

#[test]
fn the_user_can_close_a_window_and_the_program_hears_of_it() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.engine.closed_by_user(id(1));
    assert_eq!(rig.calls(), [Call::Destroy(id(1))]);
    assert_eq!(rig.heard.take(), [OverlayEvent::Closed]);
    assert!(!rig.engine.is_open(id(1)));
}

#[test]
fn a_profile_that_was_never_opened_changes_nothing() {
    let mut rig = rig();
    rig.engine.update(profile());
    rig.engine.close(id(1));
    assert_eq!(rig.calls(), []);
    assert_eq!(rig.engine.desktop().monitors[0].device_name, MAIN);
}
