//! Which panel a saved Thermaltake is, the limit of the exit and cut transfers.
//! `thermaltake.rs` replays the original, which does none of this; the schema is
//! that of `thermalright_cut.rs`.
#![cfg(feature = "thermaltake")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod blank;
mod tt;

use std::time::Duration;

use ip_panels::{ExitBudget, PanelDriver, PanelError, PanelSettings};
use ip_transport::{Clock, FakeDevice, TransportError};
use tt::{Bench, DEVICE_ID, PATH, accepted, info};

const TIMED_OUT: TransportError = TransportError::Timeout { transferred: 0 };
const OTHER: &str = r"\\?\hid#vid_264a&pid_2347#other#{guid}";

/// Two panels, each with its own fake, that accept the handshake.
fn two(bench: &Bench) -> FakeDevice {
    let other = FakeDevice::with_clock(bench.clock.clone());
    for panel in [&bench.panel, &other] {
        panel.push_read(&accepted());
        panel.push_read(&accepted());
    }
    bench.opener.set_device(OTHER, other.clone());
    bench.enumerator.set_devices(vec![info(OTHER), info(PATH)]);
    other
}

fn open(bench: &Bench, saved: &str) -> Result<(), PanelError> {
    let settings = PanelSettings::default();
    let session = bench.driver_saved(saved).open(settings, bench.context())?;
    drop(session);
    Ok(())
}

#[test]
fn the_saved_panel_is_opened_and_not_the_first_one() {
    // The original opens the first of the vendor and product.
    let bench = Bench::new();
    let other = two(&bench);
    open(&bench, DEVICE_ID).unwrap();
    assert_eq!(bench.reports().len(), 2);
    assert!(other.sent().is_empty());
}

#[test]
fn one_of_two_panels_is_never_guessed_and_a_taken_one_is_left() {
    let bench = Bench::new();
    two(&bench);
    assert_eq!(open(&bench, "gone"), Err(PanelError::NotFound));
    let _other = bench.driver_saved(r"vid_264a&pid_2347\other");
    open(&bench, "gone").unwrap();
    assert_eq!(bench.reports().len(), 2);
}

#[test]
fn a_stop_raised_before_the_opening_sends_nothing() {
    let bench = Bench::new();
    bench.stop.stop();
    assert_eq!(bench.open().err(), Some(PanelError::Stopped));
    assert!(bench.reports().is_empty());
}

#[test]
fn a_spent_budget_closes_without_a_goodbye() {
    let bench = Bench::new();
    let session = bench.greeted();
    let budget = ExitBudget::new(&bench.clock, Duration::ZERO);
    session.close(&budget).unwrap();
    assert_eq!(bench.reports().len(), 2);
}

#[test]
fn a_picture_is_cut_by_a_failed_report_and_nothing_more_is_written() {
    let bench = Bench::new();
    let mut session = bench.greeted();
    bench.encoder.sized(2500);
    bench.panel.fail_write(1, TIMED_OUT);
    let error = PanelError::Unfinished(2048);
    assert_eq!(bench.send(session.as_mut()), Err(error.clone()));
    assert_eq!(bench.send(session.as_mut()), Err(error));
    session.close(&bench.context().farewell()).unwrap();
    // Two commands, the report that left and the one that failed.
    assert_eq!(bench.reports().len(), 4);
}

#[test]
fn a_first_report_that_moved_nothing_is_a_failure_of_the_transport() {
    let bench = Bench::new();
    let mut session = bench.greeted();
    bench.encoder.sized(2500);
    bench.panel.fail_write(0, TIMED_OUT);
    let error = PanelError::Transport(TIMED_OUT);
    assert_eq!(bench.send(session.as_mut()), Err(error));
    session.close(&bench.context().farewell()).unwrap();
    assert_eq!(bench.reports().len(), 3);
}

#[test]
fn a_failed_command_of_the_handshake_is_followed_by_nothing() {
    let bench = Bench::new();
    bench.panel.fail_write(0, TIMED_OUT);
    let error = PanelError::Transport(TIMED_OUT);
    assert_eq!(bench.open().err(), Some(error));
    assert_eq!(bench.reports().len(), 1);
}

#[test]
fn a_stop_lets_the_picture_leave_whole_and_the_goodbye_follows() {
    let bench = Bench::new();
    let mut session = bench.greeted();
    bench.encoder.sized(2500);
    bench.clock.stop_at(bench.clock.now(), &bench.stop);
    bench.send(session.as_mut()).unwrap();
    session.close(&bench.context().farewell()).unwrap();
    assert_eq!(bench.reports().len(), 6);
}

#[test]
fn the_waits_are_those_of_the_original() {
    let bench = Bench::new();
    let policy = bench.driver_saved(DEVICE_ID).lifecycle_policy();
    let seconds = Duration::from_secs;
    assert_eq!(policy.start_delay, Duration::ZERO);
    assert_eq!(policy.retry_delays, [1, 1, 1, 5].map(seconds));
}

// `ThermaltakePanelDeviceTask.cs:216-217`: a black JPEG while there is no
// profile.
#[test]
fn with_no_profile_a_black_picture_leaves_at_every_period() {
    let bench = Bench::new();
    bench.encoder.sized(10);
    bench.panel.push_read(&tt::accepted());
    bench.panel.push_read(&tt::accepted());
    let mut driver = bench.driver_saved(tt::DEVICE_ID);
    blank::run_without_profile(&mut driver, bench.context(), 3);
    let reports = bench.reports();
    let pictures = reports.iter().filter(|report| report[0] == 0x5c);
    assert_eq!(pictures.count(), 3);
    assert_eq!(*bench.encoder.shapes.lock().unwrap(), [(1480, 720, [0; 3])]);
}
