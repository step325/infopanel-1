//! The numbered frame of each profile that windows, panels and the web page share, and
//! the pace of each of them.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ip_frame::{Frame, PixelFormat};
use ip_model::Guid;
use ip_render::SharedFrames;

fn profile(n: u8) -> Guid {
    Guid::from_bytes([n; 16])
}

fn frame(value: u8) -> Frame {
    let mut frame = Frame::black(2, 2, PixelFormat::Bgra8888).unwrap();
    frame.data_mut()[0] = value;
    frame
}

fn millis(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn a_profile_is_drawn_only_while_somebody_consumes_it_at_the_fastest_rate_asked() {
    let frames = SharedFrames::new();
    assert!(frames.due(millis(0)).is_empty());
    assert_eq!(frames.next_due(millis(0)), None);
    let slow = frames.subscribe(profile(1), 10);
    assert_eq!(frames.due(millis(0)), [profile(1)]);
    // The slot is taken: the next one is 100 ms later.
    assert!(frames.due(millis(50)).is_empty());
    assert_eq!(frames.next_due(millis(50)), Some(millis(50)));
    assert_eq!(frames.due(millis(100)), [profile(1)]);
    let fast = frames.subscribe(profile(1), 50);
    assert_eq!(frames.due(millis(200)), [profile(1)]);
    assert_eq!(frames.next_due(millis(200)), Some(millis(20)));
    drop(fast);
    assert_eq!(frames.due(millis(220)), [profile(1)]);
    assert_eq!(frames.next_due(millis(220)), Some(millis(100)));
    drop(slow);
    assert!(frames.due(millis(1000)).is_empty());
}

#[test]
fn a_loop_far_behind_starts_again_from_now_instead_of_catching_up() {
    let frames = SharedFrames::new();
    let _one = frames.subscribe(profile(1), 10);
    assert_eq!(frames.due(millis(0)).len(), 1);
    assert_eq!(frames.due(millis(1000)).len(), 1);
    assert!(frames.due(millis(1001)).is_empty());
    assert_eq!(frames.next_due(millis(1001)), Some(millis(99)));
    // A rate of 0 or less is one frame per second.
    let _none = frames.subscribe(profile(2), 0);
    frames.due(millis(2000));
    assert!(!frames.due(millis(2999)).contains(&profile(2)));
    assert!(frames.due(millis(3000)).contains(&profile(2)));
}

#[test]
fn the_number_changes_with_the_pixels_and_every_consumer_sees_the_same_frame() {
    let frames = SharedFrames::new();
    let first = frames.subscribe(profile(1), 10);
    let second = frames.subscribe(profile(1), 30);
    assert!(first.latest().is_none());
    frames.publish(profile(1), frame(1));
    let one = first.latest().unwrap();
    frames.publish(profile(1), frame(1));
    assert_eq!(second.latest().unwrap().number, one.number);
    assert!(Arc::ptr_eq(&one.frame, &second.latest().unwrap().frame));
    frames.publish(profile(1), frame(2));
    let two = second.latest().unwrap();
    assert!(two.number > one.number);
    assert_eq!(two.frame.data()[0], 2);
}

#[test]
fn a_frame_nobody_consumes_is_not_kept_for_the_next_one() {
    let frames = SharedFrames::new();
    frames.publish(profile(1), frame(1));
    let first = frames.subscribe(profile(1), 10);
    assert!(first.latest().is_none());
    frames.publish(profile(1), frame(1));
    drop(first);
    assert!(frames.subscribe(profile(1), 10).latest().is_none());
}

#[test]
fn each_consumer_gets_new_frames_at_its_own_pace_and_old_ones_as_a_heartbeat() {
    let frames = SharedFrames::new();
    let mut panel = frames.subscribe(profile(1), 10);
    assert!(panel.poll(millis(0)).is_none());
    frames.publish(profile(1), frame(1));
    // Nothing was delivered, so the slot is still free.
    assert!(panel.poll(millis(1)).is_some());
    frames.publish(profile(1), frame(2));
    assert!(panel.poll(millis(50)).is_none());
    assert_eq!(panel.poll(millis(101)).unwrap().frame.data()[0], 2);
    assert!(panel.poll(millis(300)).is_none());
    let again = panel.poll(millis(1101)).unwrap();
    assert_eq!(again.frame.data()[0], 2);
    panel.set_heartbeat(Duration::ZERO);
    assert!(panel.poll(millis(1201)).is_some());
    assert!(panel.poll(millis(1202)).is_none());
    panel.set_rate(1000);
    assert!(panel.poll(millis(1301)).is_some());
    assert!(panel.poll(millis(1302)).is_some());
}

#[test]
fn a_request_waits_for_the_frame_of_the_drawing_thread() {
    let frames = SharedFrames::new();
    let page = frames.subscribe(profile(1), 1);
    assert!(page.wait_newer(0, millis(10)).is_none());
    let drawing = {
        let frames = frames.clone();
        thread::spawn(move || {
            thread::sleep(millis(20));
            frames.publish(profile(1), frame(7));
        })
    };
    let got = page.wait_newer(0, Duration::from_secs(20)).unwrap();
    drawing.join().unwrap();
    assert_eq!(got.frame.data()[0], 7);
    assert!(page.wait_newer(got.number, millis(10)).is_none());
}

/// Runs the wait of a drawing thread that has just drawn at 0, does `then` while it
/// sleeps and returns what the wait said and how long it took.
fn woken_by(frames: &SharedFrames, then: impl FnOnce()) -> (bool, Duration) {
    let waiting = {
        let frames = frames.clone();
        thread::spawn(move || {
            let started = Instant::now();
            let go_on = frames.wait_due(millis(0), Duration::from_secs(20));
            (go_on, started.elapsed())
        })
    };
    thread::sleep(millis(30));
    then();
    waiting.join().unwrap()
}

#[test]
fn a_first_consumer_wakes_a_drawing_thread_that_has_nobody_to_draw_for() {
    let frames = SharedFrames::new();
    let mut held = None;
    let (go_on, took) = woken_by(&frames, || held = Some(frames.subscribe(profile(1), 60)));
    assert!(go_on);
    assert!(took < Duration::from_secs(5), "{took:?}");
    assert_eq!(frames.due(took), [profile(1)]);
}

#[test]
fn a_faster_consumer_does_not_wait_for_the_slot_of_a_slow_one() {
    for change_of_rate in [false, true] {
        let frames = SharedFrames::new();
        let mut slow = frames.subscribe(profile(1), 1);
        assert_eq!(frames.due(millis(0)).len(), 1);
        let mut fast = None;
        let (go_on, took) = woken_by(&frames, || match change_of_rate {
            true => slow.set_rate(50),
            false => fast = Some(frames.subscribe(profile(1), 50)),
        });
        assert!(go_on);
        assert!(took < millis(700), "{took:?}");
        assert_eq!(frames.due(took), [profile(1)]);
    }
}

#[test]
fn the_wait_ends_at_its_limit_and_at_a_stop() {
    let frames = SharedFrames::new();
    let started = Instant::now();
    assert!(frames.wait_due(millis(0), millis(20)));
    assert!(started.elapsed() >= millis(20));
    let (go_on, took) = woken_by(&frames, || frames.stop());
    assert!(!go_on);
    assert!(took < Duration::from_secs(5), "{took:?}");
    // Stopped for good, not only the wait that was under way.
    assert!(!frames.wait_due(millis(0), Duration::from_secs(20)));
}
