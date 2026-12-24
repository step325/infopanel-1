//! Which pictures are drawn on a window, and when.

#![allow(clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::{Call, id, profile, rect, rig};
use ip_overlay::OverlayEvent;

fn tick(rig: &mut common::Rig) {
    rig.engine.tick(Duration::ZERO);
}

#[test]
fn a_frame_is_drawn_when_its_number_changes_and_not_otherwise() {
    let mut rig = rig();
    rig.open(&profile());
    rig.calls();
    tick(&mut rig);
    assert_eq!(rig.calls(), []);
    rig.frames.publish(1);
    tick(&mut rig);
    tick(&mut rig);
    assert_eq!(rig.calls(), [Call::Present(rect(2020, 200, 300, 150), 1)]);
    rig.frames.publish(2);
    tick(&mut rig);
    assert_eq!(rig.calls(), [Call::Present(rect(2020, 200, 300, 150), 2)]);
}

#[test]
fn a_hidden_window_is_not_asked_for_frames_and_is_drawn_when_it_returns() {
    let mut rig = rig();
    let mut strict = profile();
    strict.strict_window_matching = true;
    rig.open_drawn(&strict);
    let side = rig.engine.desktop().monitors.pop().unwrap();
    rig.engine.monitors_changed();
    rig.calls();
    rig.frames.publish(2);
    tick(&mut rig);
    assert_eq!(rig.calls(), []);
    rig.engine.desktop().monitors.push(side);
    rig.engine.monitors_changed();
    let drawn = Call::Present(rect(2020, 200, 300, 150), 1);
    assert_eq!(rig.calls(), [drawn, Call::Show(id(1))]);
}

#[test]
fn a_drawing_that_fails_is_told_once_until_one_succeeds() {
    let mut rig = rig();
    rig.open_drawn(&profile());
    rig.engine.desktop().refuse_frames = true;
    for number in [2, 3] {
        rig.frames.publish(number);
        tick(&mut rig);
    }
    assert!(matches!(rig.heard.take()[..], [OverlayEvent::Failed(_)]));
    rig.engine.desktop().refuse_frames = false;
    rig.frames.publish(4);
    tick(&mut rig);
    rig.engine.desktop().refuse_frames = true;
    rig.frames.publish(5);
    tick(&mut rig);
    assert!(matches!(rig.heard.take()[..], [OverlayEvent::Failed(_)]));
}
