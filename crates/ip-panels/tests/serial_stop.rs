//! A stop or a failure in the middle of a picture. The protocols cannot
//! resynchronize: a panel left waiting takes the commands as pixels. The C#
//! finishes the picture before `ScreenOff` (`TuringPanelSerialTask.cs:111-207`,
//! deduced); the padding of a picture cut short is ours and tried on no panel.
//! The nearest,
//! `serial_driver.rs::no_message_starts_once_the_exit_budget_of_a_stop_is_spent`,
//! stops before the first byte. The lengths of the whole pictures are those of
//! the sessions observed by `tools/oracle/turing-serial`.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use std::time::Duration;

use ip_panels::turing_serial::TuringSerialModel;
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings};
use ip_transport::{Clock, TransportError};
use serial_bench::{Bench, Speed, TIMED_OUT, black, filler, greeting};

const A: TuringSerialModel = TuringSerialModel::Turing35;
const C: TuringSerialModel = TuringSerialModel::Rev5Inch;
const E: TuringSerialModel = TuringSerialModel::Rev8Inch;
const WHOLE_A: usize = 307_206;
const WHOLE_C: usize = 1_543_000;
const WHOLE_E: usize = 3_702_000;

fn bytes(bench: &Bench) -> usize {
    bench.port.sent().iter().map(Vec::len).sum()
}

fn send_black(bench: &Bench, session: &mut dyn PanelSession) -> Result<(), PanelError> {
    let (width, height) = bench.model.size();
    session.send(&black(width, height), bench.context())
}

fn open_at(bench: &Bench, driver: &mut dyn PanelDriver) -> Box<dyn PanelSession> {
    bench.greet(greeting(bench.model));
    driver
        .open(PanelSettings::default(), bench.context())
        .ok()
        .unwrap()
}

// A port takes the first writes into its buffer at once and then slows down to
// the line, so the speed seen at the stop says nothing about what is left.
#[test]
fn a_stop_lets_the_picture_under_way_reach_a_slow_panel_whole() {
    let at = Speed::writes_at;
    let buffered = |bytes| Speed::slowing(1_000_000_000, bytes, 11_520);
    let cases = [
        (A, at(11_520), 100, WHOLE_A, 6),
        (A, at(60_000), 100, WHOLE_A, 6),
        (C, at(400_000), 100, WHOLE_C, 250),
        (E, at(1_000_000), 100, WHOLE_E, 250),
        (A, buffered(16_390), 1, WHOLE_A, 6),
        (A, buffered(16_390), 300, WHOLE_A, 6),
        (A, buffered(65_536), 1500, WHOLE_A, 6),
    ];
    for (model, speed, stop_after, whole, off) in cases {
        let bench = Bench::new(model);
        let mut driver = bench.driver_at(speed);
        let mut session = open_at(&bench, &mut driver);
        let instant = bench.clock.now() + Duration::from_millis(stop_after);
        bench.clock.stop_at(instant, &bench.stop);
        let before = bytes(&bench);
        let sent = send_black(&bench, session.as_mut());
        // Questions that follow the picture may find the budget spent.
        assert!(
            matches!(sent, Ok(()) | Err(PanelError::Stopped)),
            "{sent:?}"
        );
        assert_eq!(
            bytes(&bench) - before,
            whole,
            "{model:?} after {stop_after}"
        );
        session.close(&bench.context().farewell()).unwrap();
        assert_eq!(bytes(&bench) - before, whole + off);
    }
}

/// Stops a picture to a panel that slows to `then` bytes a second, and checks
/// that it is given up within `limit` and not told to switch off.
fn given_up_at(then: u64, limit: std::ops::Range<u64>) {
    let bench = Bench::new(C);
    let mut driver = bench.driver_at(Speed::slowing(1_000_000, 100_000, then));
    let mut session = open_at(&bench, &mut driver);
    let started = bench.clock.now();
    bench
        .clock
        .stop_at(started + Duration::from_millis(50), &bench.stop);
    let before = bytes(&bench);
    let sent = send_black(&bench, session.as_mut());
    assert_eq!(sent, Err(PanelError::Transport(TIMED_OUT)));
    let took = (bench.clock.now() - started).as_secs();
    assert!(limit.contains(&took), "{took} s");
    let left = WHOLE_C - (bytes(&bench) - before);
    let closed = session.close(&bench.context().farewell());
    assert_eq!(closed, Err(PanelError::Unfinished(left)));
    assert_eq!(bytes(&bench) - before, WHOLE_C - left);
}

#[test]
fn a_panel_that_stops_keeping_up_is_given_up_and_not_told_to_switch_off() {
    // The first write that misses its own deadline ends it.
    given_up_at(10, 0..5);
}

// Every write is in time, but the whole would take over thirteen minutes: the
// limit is twice the time of the line, about four for what is left.
#[test]
fn a_panel_slower_than_half_the_line_is_given_up_at_the_ceiling() {
    given_up_at(2_000, 240..265);
}

/// Cuts a picture at a failed write, then opens again: returns the writes.
fn reopened_after(bench: &Bench, skip: usize, error: TransportError) -> Vec<Vec<u8>> {
    let mut driver = bench.driver();
    let mut session = open_at(bench, &mut driver);
    bench.port.fail_write(skip, error.clone());
    let sent = send_black(bench, session.as_mut());
    assert_eq!(sent, Err(PanelError::Transport(error)));
    let _ = session.close(&bench.context().farewell());
    bench.port.reconnect();
    let before = bench.port.sent().len();
    open_at(bench, &mut driver);
    bench.port.sent().split_off(before)
}

#[test]
fn a_picture_cut_short_is_made_up_with_zeros_before_the_next_greeting() {
    let writes = reopened_after(&Bench::new(C), 100, TIMED_OUT);
    let (zeros, first) = filler(&writes);
    assert_eq!(zeros, WHOLE_C - 100 * 250);
    assert_eq!(first[..3], [0x01, 0xef, 0x69]);
}

// Revision A: the header, one piece and a part of the second got through.
#[test]
fn the_bytes_of_a_write_cut_half_way_are_not_made_up_again() {
    let short = TransportError::ShortWrite {
        expected: 4096,
        written: 96,
    };
    for part in [TransportError::Timeout { transferred: 96 }, short] {
        let writes = reopened_after(&Bench::new(A), 2, part);
        let (zeros, first) = filler(&writes);
        assert_eq!(zeros, 320 * 480 * 2 - 4096 - 96);
        // Screen on.
        assert_eq!(first, [0, 0, 0, 0, 0, 109]);
    }
}

// A panel that was unplugged starts over and waits for nothing. A system error
// is how a port may tell of it.
#[test]
fn an_unplugged_panel_is_owed_nothing() {
    for error in [
        TransportError::Disconnected,
        TransportError::System("EIO".to_owned()),
    ] {
        let writes = reopened_after(&Bench::new(C), 100, error);
        assert_eq!(filler(&writes).0, 0);
    }
}

#[test]
fn zeros_that_do_not_leave_are_still_owed() {
    let bench = Bench::new(A);
    let mut driver = bench.driver();
    let mut session = open_at(&bench, &mut driver);
    bench.port.fail_write(1, TIMED_OUT);
    assert!(send_black(&bench, session.as_mut()).is_err());
    let _ = session.close(&bench.context().farewell());
    bench.port.fail_write(0, TIMED_OUT);
    let refused = driver.open(PanelSettings::default(), bench.context()).err();
    assert_eq!(refused, Some(PanelError::Transport(TIMED_OUT)));
    let before = bench.port.sent().len();
    open_at(&bench, &mut driver);
    let writes = bench.port.sent().split_off(before);
    assert_eq!(filler(&writes).0, 320 * 480 * 2);
}
