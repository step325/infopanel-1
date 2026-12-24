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
use serial_bench::{Bench, Speed, TIMED_OUT, black, greeting};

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

#[test]
fn a_stop_lets_the_picture_under_way_reach_a_slow_panel_whole() {
    let cases = [
        (A, 11_520, WHOLE_A, 6),
        (A, 60_000, WHOLE_A, 6),
        (C, 400_000, WHOLE_C, 250),
        (E, 1_000_000, WHOLE_E, 250),
    ];
    for (model, rate, whole, off) in cases {
        let bench = Bench::new(model);
        let mut driver = bench.driver_at(Speed::writes_at(rate));
        let mut session = open_at(&bench, &mut driver);
        let instant = bench.clock.now() + Duration::from_millis(100);
        bench.clock.stop_at(instant, &bench.stop);
        let before = bytes(&bench);
        let sent = send_black(&bench, session.as_mut());
        // Questions that follow the picture may find the budget spent.
        assert!(
            matches!(sent, Ok(()) | Err(PanelError::Stopped)),
            "{sent:?}"
        );
        assert_eq!(bytes(&bench) - before, whole, "{model:?} at {rate}");
        session.close(&bench.context().farewell()).unwrap();
        assert_eq!(bytes(&bench) - before, whole + off);
    }
}

#[test]
fn a_panel_that_stops_keeping_up_is_given_up_and_not_told_to_switch_off() {
    let bench = Bench::new(C);
    let mut driver = bench.driver_at(Speed::slowing(1_000_000, 100_000, 10));
    let mut session = open_at(&bench, &mut driver);
    let started = bench.clock.now();
    bench
        .clock
        .stop_at(started + Duration::from_millis(50), &bench.stop);
    let before = bytes(&bench);
    let sent = send_black(&bench, session.as_mut());
    assert_eq!(sent, Err(PanelError::Transport(TIMED_OUT)));
    // One slow write of 25 s is under way when the limit passes.
    assert!(bench.clock.now() - started < Duration::from_secs(30));
    let left = WHOLE_C - (bytes(&bench) - before);
    let closed = session.close(&bench.context().farewell());
    assert_eq!(closed, Err(PanelError::Unfinished(left)));
    assert_eq!(bytes(&bench) - before, WHOLE_C - left);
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

/// The zeros at the start of the writes, and the first write that is not.
fn filler(writes: &[Vec<u8>]) -> (usize, &[u8]) {
    let zeros = writes.iter().take_while(|w| w.iter().all(|&b| b == 0));
    let (count, length) = zeros.fold((0, 0), |(n, sum), w| (n + 1, sum + w.len()));
    (length, &writes[count])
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
    let part = TransportError::Timeout { transferred: 96 };
    let writes = reopened_after(&Bench::new(A), 2, part);
    let (zeros, first) = filler(&writes);
    assert_eq!(zeros, 320 * 480 * 2 - 4096 - 96);
    // Screen on.
    assert_eq!(first, [0, 0, 0, 0, 0, 109]);
}

// A panel that was unplugged starts over and waits for nothing.
#[test]
fn an_unplugged_panel_is_owed_nothing() {
    let writes = reopened_after(&Bench::new(C), 100, TransportError::Disconnected);
    assert_eq!(filler(&writes).0, 0);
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
