//! What a panel is still owed of a message cut short, between one opening and
//! the next. The padding is ours and tried on no panel; that a panel unplugged
//! starts over is assumed, not observed. The nearest, `serial_stop.rs`, holds
//! the cut itself and the reopening by the same driver.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, clippy::panic, reason = "helpers of the tests")]

mod serial_bench;

use std::time::Duration;

use ip_panels::turing_serial::{TuringSerialDriver, TuringSerialModel};
use ip_panels::{PanelDriver, PanelError, PanelSettings};
use ip_transport::{Clock, StopSignal, TransportError};
use serial_bench::{Bench, SAVED_ID, Speed, TIMED_OUT, black, filler, listed};

const A: TuringSerialModel = TuringSerialModel::Turing35;
const SCREEN_ON: [u8; 6] = [0, 0, 0, 0, 0, 109];

/// Opens with `driver` and returns the failure, if any.
fn refused(bench: &Bench, driver: &mut TuringSerialDriver) -> Option<PanelError> {
    driver.open(PanelSettings::default(), bench.context()).err()
}

/// Cuts the picture of a 3.5" at its second write by a deadline.
fn cut(bench: &Bench, driver: &mut TuringSerialDriver) {
    let mut session = driver
        .open(PanelSettings::default(), bench.context())
        .ok()
        .unwrap();
    bench.port.fail_write(1, TIMED_OUT);
    assert!(session.send(&black(320, 480), bench.context()).is_err());
    let _ = session.close(&bench.context().farewell());
}

/// Opens again and returns the zeros sent and the first command.
fn reopened(bench: &Bench, driver: &mut TuringSerialDriver) -> (usize, Vec<u8>) {
    let before = bench.port.sent().len();
    assert_eq!(refused(bench, driver), None);
    let writes = bench.port.sent().split_off(before);
    let (zeros, first) = filler(&writes);
    (zeros, first.to_vec())
}

// The natural answer to a stuck screen: unplug it and plug it again.
#[test]
fn a_panel_found_absent_after_a_cut_is_owed_nothing() {
    let bench = Bench::new(A);
    let mut driver = bench.driver();
    cut(&bench, &mut driver);
    bench.enumerator.set_devices(Vec::new());
    assert_eq!(refused(&bench, &mut driver), Some(PanelError::NotFound));
    bench
        .enumerator
        .set_devices(vec![listed("COM3", SAVED_ID, A)]);
    assert_eq!(reopened(&bench, &mut driver), (0, SCREEN_ON.to_vec()));
}

#[test]
fn an_opening_that_answers_disconnected_forgets_what_was_owed() {
    let bench = Bench::new(A);
    let mut driver = bench.driver();
    cut(&bench, &mut driver);
    bench.opener.fail_next(TransportError::Disconnected);
    assert!(refused(&bench, &mut driver).is_some());
    assert_eq!(reopened(&bench, &mut driver).0, 0);
}

#[test]
fn zeros_refused_by_a_system_error_are_not_owed_any_more() {
    let bench = Bench::new(A);
    let mut driver = bench.driver();
    cut(&bench, &mut driver);
    let broken = TransportError::System("EIO".to_owned());
    bench.port.fail_write(0, broken.clone());
    let failed = Some(PanelError::Transport(broken));
    assert_eq!(refused(&bench, &mut driver), failed);
    assert_eq!(reopened(&bench, &mut driver).0, 0);
}

// A stop is what ends a driver: the next one is new.
#[test]
fn a_new_driver_makes_up_what_a_stop_cut() {
    let mut bench = Bench::new(A);
    let mut driver = bench.driver_at(Speed::slowing(1_000_000, 8_000, 10));
    let mut session = driver
        .open(PanelSettings::default(), bench.context())
        .ok()
        .unwrap();
    let at = bench.clock.now() + Duration::from_millis(1);
    bench.clock.stop_at(at, &bench.stop);
    assert!(session.send(&black(320, 480), bench.context()).is_err());
    let closed = session.close(&bench.context().farewell());
    let Err(PanelError::Unfinished(owed)) = closed else {
        panic!("{closed:?}");
    };
    drop(driver);
    bench.stop = StopSignal::new();
    assert_eq!(reopened(&bench, &mut bench.driver()).0, owed);
}

#[test]
fn what_one_panel_is_owed_is_not_sent_to_another() {
    let bench = Bench::new(A);
    cut(&bench, &mut bench.driver());
    bench.opener.set_device("COM4", bench.port.clone());
    bench
        .enumerator
        .set_devices(vec![listed("COM4", "other", A)]);
    let mut other = TuringSerialDriver::new(A, "other", "COM4", bench.links());
    assert_eq!(reopened(&bench, &mut other).0, 0);
}
