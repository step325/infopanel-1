//! What the windows alone see of a profile: its frame with the `FPS` band on it, beside
//! the clean one of everybody else. The nearest tests are those of `shared.rs`, which
//! know one frame for all.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::time::Duration;

use ip_frame::{Frame, PixelFormat};
use ip_model::Guid;
use ip_render::SharedFrames;

const PROFILE: Guid = Guid::from_bytes([7; 16]);

fn frame(value: u8) -> Frame {
    let mut frame = Frame::black(2, 2, PixelFormat::Bgra8888).unwrap();
    frame.data_mut()[0] = value;
    frame
}

#[test]
fn publishing_says_whether_the_picture_of_the_profile_changed() {
    let frames = SharedFrames::new();
    assert!(!frames.publish(PROFILE, frame(1)), "nobody consumes it");
    let _page = frames.subscribe(PROFILE, 10);
    assert!(frames.publish(PROFILE, frame(1)));
    assert!(!frames.publish(PROFILE, frame(1)));
    assert!(frames.publish(PROFILE, frame(2)));
}

#[test]
fn a_window_gets_the_banded_frame_and_the_others_the_clean_one() {
    let frames = SharedFrames::new();
    let panel = frames.subscribe(PROFILE, 10);
    let mut window = frames.subscribe_window(PROFILE, 10);
    frames.publish_banded(PROFILE, frame(1), Some(frame(9)));
    assert_eq!(panel.latest().unwrap().frame.data()[0], 1);
    let first = window.poll(Duration::ZERO).unwrap();
    assert_eq!(first.frame.data()[0], 9);
    // The clean picture stays while the figures change.
    assert!(!frames.publish_banded(PROFILE, frame(1), Some(frame(8))));
    let next = window.poll(Duration::from_millis(100)).unwrap();
    assert_eq!(next.frame.data()[0], 8);
    assert!(next.number > first.number);
    // Without a band the window sees what everybody sees.
    frames.publish(PROFILE, frame(1));
    let plain = window.poll(Duration::from_millis(200)).unwrap();
    assert!(Arc::ptr_eq(&plain.frame, &panel.latest().unwrap().frame));
}
