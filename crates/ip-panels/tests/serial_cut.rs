//! A message cut short ends the session: nothing more is written on that
//! connection, and the next opening starts from scratch, as in the C#. That a
//! panel left waiting stays so until plugged in again is accepted, and tried on
//! no panel. The nearest, `serial_stop.rs`, holds the cuts that a stop causes.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use ip_panels::turing_serial::{SerialVariant, TuringSerialModel};
use ip_panels::{PanelError, PanelSession};
use ip_transport::{Operation, TransportError};
use serial_bench::{Bench, SAVED_ID, TIMED_OUT, black, greeting, listed};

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
    // Revision A: the header, one piece and a part of the second got through;
    // or no more than a part of the header.
    let header = TransportError::Timeout { transferred: 3 };
    let cases = [
        (A, 0, header, WHOLE_A + 3),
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

// A system error is how a port may tell of an unplugging: it is reported as it
// is, but the panel may still be there, waiting for the rest.
#[test]
fn a_panel_that_may_be_gone_is_told_nothing_more() {
    for error in [
        TransportError::Disconnected,
        TransportError::System("EIO".to_owned()),
    ] {
        let bench = Bench::new(C);
        let mut session = bench.open();
        bench.port.fail_write(100, error.clone());
        let failed = Err(PanelError::Transport(error.clone()));
        assert_eq!(send_black(&bench, session.as_mut()), failed);
        let before = bench.port.sent().len();
        // At most: how much of the failed write left is not known.
        let unfinished = Err(PanelError::Unfinished(WHOLE_C - 100 * 250));
        assert_eq!(session.close(&bench.context().farewell()), unfinished);
        assert_eq!(bench.port.sent().len(), before, "{error}");
    }
}

fn discards(bench: &Bench) -> usize {
    let records = bench.port.records().into_iter();
    records
        .filter(|record| {
            matches!(
                record.operation,
                Operation::DiscardInput | Operation::DiscardOutput
            )
        })
        .count()
}

// The Linux port empties the buffers of a revision E port before closing it.
#[test]
fn a_session_cut_short_does_not_empty_the_buffers() {
    let bench = Bench::new(E);
    bench.greet(greeting(E));
    let driver = bench.driver().with_variant(SerialVariant::LINUX);
    let mut session = bench.open_with(driver).ok().unwrap();
    bench.port.fail_write(1, TIMED_OUT);
    assert!(send_black(&bench, session.as_mut()).is_err());
    let before = discards(&bench);
    assert!(session.close(&bench.context().farewell()).is_err());
    assert_eq!(discards(&bench), before);
}

// With blocks grouped the first write is already up to 64 KiB of the message.
#[test]
fn a_first_write_that_does_not_tell_what_left_ends_the_writes() {
    let error = TransportError::System("EIO".to_owned());
    let bench = Bench::new(C);
    let mut session = bench.open();
    bench.port.fail_write(0, error.clone());
    let failed = Err(PanelError::Transport(error));
    assert_eq!(send_black(&bench, session.as_mut()), failed);
    let before = bench.port.sent().len();
    let unfinished = Err(PanelError::Unfinished(WHOLE_C));
    assert_eq!(session.close(&bench.context().farewell()), unfinished);
    assert_eq!(bench.port.sent().len(), before);
}
