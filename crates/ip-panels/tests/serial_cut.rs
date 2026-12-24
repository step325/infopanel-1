//! A message cut short ends the session: nothing more is written on that
//! connection, and the next opening starts from scratch, as in the C#. That a
//! panel left waiting stays so until plugged in again is accepted, and tried on
//! no panel. The nearest, `serial_stop.rs`, holds the cuts that a stop causes.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use ip_panels::turing_serial::TuringSerialModel;
use ip_panels::{PanelError, PanelSession};
use ip_transport::TransportError;
use serial_bench::{Bench, SAVED_ID, TIMED_OUT, black, listed};

const A: TuringSerialModel = TuringSerialModel::Turing35;
const C: TuringSerialModel = TuringSerialModel::Rev5Inch;
const E: TuringSerialModel = TuringSerialModel::Rev8Inch;
const WHOLE_A: usize = 320 * 480 * 2;
const WHOLE_C: usize = 1_543_000;

fn send_black(bench: &Bench, session: &mut dyn PanelSession) -> Result<(), PanelError> {
    let (width, height) = bench.model.size();
    session.send(&black(width, height), bench.context())
}

/// Opens and fails the write of the first picture that follows `skip` others.
fn cut(bench: &Bench, skip: usize, error: TransportError) -> Box<dyn PanelSession> {
    let mut session = bench.open();
    bench.port.fail_write(skip, error);
    assert!(send_black(bench, session.as_mut()).is_err());
    session
}

/// The writes of one more opening by a new driver.
fn opening(bench: &Bench) -> Vec<Vec<u8>> {
    let before = bench.port.sent().len();
    drop(bench.open());
    bench.port.sent().split_off(before)
}

#[test]
fn a_session_cut_short_writes_nothing_more() {
    let short = TransportError::ShortWrite {
        expected: 4096,
        written: 96,
    };
    let part = TransportError::Timeout { transferred: 96 };
    // Revision A: the header, one piece and a part of the second got through.
    let cases = [
        (A, 2, part, WHOLE_A - 4096 - 96),
        (A, 2, short, WHOLE_A - 4096 - 96),
        (A, 1, TIMED_OUT, WHOLE_A),
        (C, 100, TIMED_OUT, WHOLE_C - 100 * 250),
    ];
    for (model, skip, error, left) in cases {
        let bench = Bench::new(model);
        let mut session = bench.open();
        bench.port.fail_write(skip, error);
        let unfinished = Err(PanelError::Unfinished(left));
        assert_eq!(send_black(&bench, session.as_mut()), unfinished);
        let before = bench.port.sent().len();
        assert_eq!(send_black(&bench, session.as_mut()), unfinished);
        assert_eq!(session.set_brightness(30, bench.context()), unfinished);
        assert_eq!(session.close(&bench.context().farewell()), unfinished);
        assert_eq!(bench.port.sent().len(), before, "{model:?}");
    }
}

#[test]
fn a_new_session_starts_with_the_usual_opening_and_no_filler() {
    for (model, skip) in [(A, 1), (C, 100), (E, 100)] {
        let usual = opening(&Bench::new(model));
        let bench = Bench::new(model);
        drop(cut(&bench, skip, TIMED_OUT));
        assert_eq!(opening(&bench), usual, "{model:?}");
    }
}

// The natural answer to a stuck screen, given while no driver looks for it.
#[test]
fn a_panel_plugged_in_again_unseen_gets_the_usual_opening() {
    let usual = opening(&Bench::new(C));
    let bench = Bench::new(C);
    let session = cut(&bench, 100, TIMED_OUT);
    let _ = session.close(&bench.context().farewell());
    bench.enumerator.set_devices(Vec::new());
    bench.port.reconnect();
    bench
        .enumerator
        .set_devices(vec![listed("COM3", SAVED_ID, C)]);
    assert_eq!(opening(&bench), usual);
}

// A system error is how a port may tell of an unplugging.
#[test]
fn a_panel_that_may_be_gone_is_a_failure_of_the_transport() {
    for error in [
        TransportError::Disconnected,
        TransportError::System("EIO".to_owned()),
    ] {
        let bench = Bench::new(C);
        let mut session = bench.open();
        bench.port.fail_write(100, error.clone());
        let failed = Err(PanelError::Transport(error.clone()));
        assert_eq!(send_black(&bench, session.as_mut()), failed);
        let closed = session.close(&bench.context().farewell());
        assert!(
            !matches!(closed, Err(PanelError::Unfinished(_))),
            "{error}: {closed:?}"
        );
    }
}
