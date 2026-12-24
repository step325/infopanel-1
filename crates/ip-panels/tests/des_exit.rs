//! Waits, stops and the exit sequence. Deduced from the two C# tasks, whose
//! waits cannot be interrupted and whose exit sequence has no limit.
#![cfg(all(feature = "turing-usb", feature = "lianli"))]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod common;
mod des;

use std::time::Duration;

use des::{Bench, TIMED_OUT, answer, commands, level, red};
use ip_panels::{PanelDriver, PanelError, PanelSettings};
use ip_transport::{Clock, TransportError};

fn millis(values: &[u64]) -> Vec<Duration> {
    values.iter().copied().map(Duration::from_millis).collect()
}

fn ids(bench: &Bench) -> Vec<u8> {
    commands(&bench.panel).iter().map(|c| c[0]).collect()
}

#[test]
fn the_waits_of_the_handshake_are_those_of_the_csharp() {
    let turing = Bench::new(false);
    turing.open().ok().unwrap();
    assert_eq!(turing.clock.sleeps(), millis(&[200, 200, 200, 200]));
    let lian_li = Bench::new(true);
    lian_li.open().ok().unwrap();
    let waits = [200, 200, 200, 50, 50, 50, 50, 200, 200];
    assert_eq!(lian_li.clock.sleeps(), millis(&waits));
}

#[test]
fn a_stop_during_the_handshake_still_sends_the_exit_sequence() {
    for (lian_li, expected) in [(false, vec![10, 14]), (true, vec![10, 123, 14])] {
        let bench = Bench::new(lian_li);
        for _ in 0..3 {
            answer(&bench.panel, Some(&level(0)));
        }
        bench.clock.stop_at(Duration::from_millis(100), &bench.stop);
        let stopped = bench
            .driver()
            .open(PanelSettings::default(), bench.context())
            .err();
        assert_eq!(stopped, Some(PanelError::Stopped));
        assert_eq!(ids(&bench), expected);
    }
}

#[test]
fn a_stop_raised_before_the_handshake_sends_nothing() {
    let bench = Bench::new(true);
    bench.stop.stop();
    let stopped = bench
        .driver()
        .open(PanelSettings::default(), bench.context())
        .err();
    assert_eq!(stopped, Some(PanelError::Stopped));
    assert!(bench.panel.sent().is_empty());
}

#[test]
fn a_hung_screen_cannot_stretch_the_exit_sequence_past_its_budget() {
    for lian_li in [false, true] {
        let bench = Bench::new(lian_li);
        let session = bench.open().ok().unwrap();
        for _ in 0..2 {
            bench.panel.fail_write(0, TIMED_OUT);
        }
        let started = bench.clock.now();
        let closed = session.close(&bench.context().farewell());
        assert_eq!(closed, Err(PanelError::Transport(TIMED_OUT)));
        // The flushes, 10 ms each, are outside the deadlines of the transfers.
        let spent = bench.clock.now() - started;
        assert!(spent <= Duration::from_millis(3020), "{spent:?}");
    }
}

#[test]
fn an_unplugged_screen_is_not_sent_the_rest_of_the_exit_sequence() {
    let bench = Bench::new(true);
    let session = bench.open().ok().unwrap();
    bench.panel.disconnect();
    let before = bench.panel.records().len();
    let closed = session.close(&bench.context().farewell());
    let gone = PanelError::Transport(TransportError::Disconnected);
    assert_eq!(closed, Err(gone));
    // The flush that finds it gone, and the closing of the channel.
    assert_eq!(bench.panel.records().len(), before + 2);
}

#[test]
fn a_turing_command_that_does_not_leave_is_not_followed_by_its_picture() {
    let bench = Bench::new(false);
    let mut session = bench.open().ok().unwrap();
    bench.panel.fail_write(0, TIMED_OUT);
    let before = bench.panel.sent().len();
    let failed = session.send(&red(480, 1920), bench.context());
    assert_eq!(failed, Err(PanelError::Transport(TIMED_OUT)));
    assert_eq!(bench.panel.sent().len(), before + 1);
}

// `WaitForBufferDrain` gives up after 1000 questions; a stop ends it at once.
#[test]
fn a_buffer_that_stays_full_is_not_waited_for_for_ever() {
    for (stop_after, questions) in [(None, 1000), (Some(100), 8)] {
        let bench = Bench::new(true);
        let mut session = bench.open().ok().unwrap();
        for _ in 0..1002 {
            answer(&bench.panel, Some(&level(9)));
        }
        if let Some(millis) = stop_after {
            let instant = bench.clock.now() + Duration::from_millis(millis);
            bench.clock.stop_at(instant, &bench.stop);
        }
        let before = ids(&bench).len();
        session.send(&red(480, 1920), bench.context()).unwrap();
        let asked = ids(&bench)[before..]
            .iter()
            .filter(|&&id| id == 122)
            .count();
        assert_eq!(asked, questions);
    }
}
