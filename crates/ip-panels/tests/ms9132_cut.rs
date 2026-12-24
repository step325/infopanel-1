//! Failed writes and stops: a picture cut short ends the session.

#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::ms9132::Ms9132Kind;
use ip_panels::{ExitBudget, PanelError, PanelSession};
use ip_transport::{Operation, TransportError};
use ms9::{Bench, fitting};

const CHUNK: usize = 65536;
const DS339_FRAME: usize = 376 * 960 * 3 + 16;

fn close(bench: &Bench, session: Box<dyn PanelSession>) {
    let context = bench.context();
    let budget = ExitBudget::new(context.clock, context.exit_budget);
    session.close(&budget).unwrap();
}

/// Sends one picture whose write number `chunk` fails with `error`; returns the
/// error and what was written from the picture on.
fn fail(bench: &Bench, chunk: usize, error: TransportError) -> (PanelError, Vec<Operation>) {
    let mut session = bench.open(100);
    let before = bench.panel.operations().len();
    let frame = fitting(session.as_ref());
    bench.panel.fail_write(chunk, error);
    let failed = session.send(&frame, bench.context()).unwrap_err();
    // Nothing more goes out, whatever is asked.
    assert_eq!(session.send(&frame, bench.context()), Err(failed.clone()));
    close(bench, session);
    let after = bench.panel.operations().split_off(before);
    (failed, after)
}

fn written(operations: &[Operation]) -> usize {
    operations
        .iter()
        .filter(|op| op.payload().is_some())
        .count()
}

fn resets(operations: &[Operation]) -> usize {
    let halt = |op: &&Operation| matches!(op, Operation::ClearHalt { .. });
    operations.iter().filter(halt).count()
}

#[test]
fn a_picture_cut_half_way_leaves_the_panel_powered_and_silent() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let error = TransportError::Timeout { transferred: 100 };
    let (failed, after) = fail(&bench, 2, error);
    let left = DS339_FRAME - 2 * CHUNK - 100;
    assert_eq!(failed, PanelError::Unfinished(left));
    // Three writes, the reset of the pipe of the C#, and no power off.
    assert_eq!(written(&after), 3);
    assert_eq!(resets(&after), 1);
}

#[test]
fn a_first_write_that_moves_nothing_cuts_nothing_but_ends_the_session() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let error = TransportError::Timeout { transferred: 0 };
    let (failed, after) = fail(&bench, 0, error.clone());
    assert_eq!(failed, PanelError::Transport(error));
    assert_eq!(written(&after), 1);
}

#[test]
fn an_unplugged_vmax_reports_the_error_of_the_transport() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    let (failed, after) = fail(&bench, 1, TransportError::Disconnected);
    assert_eq!(failed, PanelError::Transport(TransportError::Disconnected));
    assert_eq!(written(&after), 2);
}

#[test]
fn a_stop_lets_the_picture_under_way_finish() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let mut session = bench.open(100);
    let before = bench.panel.operations().len();
    let frame = fitting(session.as_ref());
    bench.stop.stop();
    session.send(&frame, bench.context()).unwrap();
    let after = bench.panel.operations().split_off(before);
    let bytes: usize = after
        .iter()
        .filter_map(|op| match op {
            Operation::BulkWrite { data, .. } => Some(data.len()),
            _ => None,
        })
        .sum();
    assert_eq!(bytes, DS339_FRAME);
}

/// Stops the opening at an instant of the startup and returns the reports set.
fn stopped_at(kind: Ms9132Kind, millis: u64) -> Vec<Vec<u8>> {
    let bench = Bench::new(kind);
    let name = match kind {
        Ms9132Kind::Ds339 => ("ds339.txt", "native"),
        Ms9132Kind::Vmax46 => ("vmax.txt", "default"),
    };
    ms9::queue(&bench.panel, &bench.edid, &ms9::case(name.0, name.1));
    let at = std::time::Duration::from_millis(millis);
    bench.clock.stop_at(at, &bench.stop);
    let opened = bench.open_with(bench.driver(), 100);
    assert_eq!(opened.err(), Some(PanelError::Stopped));
    bench.panel.sent()
}

#[test]
fn a_stop_during_the_ds339_startup_powers_off_what_was_powered_on() {
    // The power on is the tenth report: a stop after it undoes it.
    let sent = stopped_at(Ms9132Kind::Ds339, 150);
    assert_eq!(sent.last().unwrap()[..3], [0xa6, 0x07, 0x00]);
    assert!(sent.iter().any(|report| report[..3] == [0xa6, 0x07, 0x01]));
    assert!(sent.iter().all(|report| report[..2] != [0xa6, 0x04]));
}

#[test]
fn a_stop_before_the_power_on_powers_nothing_off() {
    let sent = stopped_at(Ms9132Kind::Ds339, 20);
    assert!(sent.iter().all(|report| report[..2] != [0xa6, 0x07]));
}

#[test]
fn the_vmax_has_no_power_off_even_when_stopped() {
    let sent = stopped_at(Ms9132Kind::Vmax46, 200);
    assert!(sent.iter().all(|report| report[..3] != [0xa6, 0x07, 0x00]));
}

#[test]
fn a_frame_of_another_size_is_refused_and_nothing_is_written() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let mut session = bench.open(100);
    let before = bench.panel.operations().len();
    let wrong = ms9::gradient(320, 960);
    let refused = session.send(&wrong, bench.context());
    assert!(matches!(refused, Err(PanelError::Frame(_))));
    assert_eq!(bench.panel.operations().len(), before);
}
