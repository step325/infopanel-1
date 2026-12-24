//! The fake clock: waits are recorded and pass at once.

use std::time::Duration;

use ip_transport::{
    BulkTransport, Clock, FakeClock, FakeDevice, OutEndpoint, StopSignal, Timeout, WallTime,
};

#[test]
fn sleeping_moves_the_clock_without_waiting() {
    let clock = FakeClock::new();
    let started = std::time::Instant::now();
    clock.sleep(Duration::from_secs(3600));
    clock.advance(Duration::from_millis(5));
    assert!(started.elapsed() < Duration::from_secs(60));
    assert_eq!(clock.now(), Duration::from_millis(3_600_005));
    assert_eq!(clock.sleeps(), vec![Duration::from_secs(3600)]);
}

#[test]
fn the_wall_clock_runs_with_the_monotonic_one_and_keeps_its_offset() {
    let clock = FakeClock::new();
    clock.sleep(Duration::from_secs(1));
    let start = WallTime {
        unix_millis: 1_700_000_000_000,
        utc_offset_seconds: 3600,
    };
    clock.set_wall_time(start);
    assert_eq!(clock.wall_time(), start);
    clock.sleep(Duration::from_millis(250));
    let later = WallTime {
        unix_millis: 1_700_000_000_250,
        ..start
    };
    assert_eq!(clock.wall_time(), later);
}

// Beada waits 1000 ms after `PanelLinkReset` (`BeadaPanelDeviceTask.cs:176`):
// a driver test reads the instant of each write.
#[test]
fn a_shared_clock_dates_the_writes_around_a_wait() {
    let clock = FakeClock::new();
    let mut device = FakeDevice::with_clock(clock.clone());
    let shared: &dyn Clock = &clock;
    let out = OutEndpoint::new(0x02);
    device.write(out, &[2], Timeout::from_millis(2000)).unwrap();
    shared.sleep(Duration::from_millis(1000));
    device.write(out, &[3], Timeout::from_millis(2000)).unwrap();
    let instants: Vec<_> = device.records().iter().map(|record| record.at).collect();
    assert_eq!(instants, vec![Duration::ZERO, Duration::from_millis(1000)]);
}

// The C# cancels its 10 s backoff with the token
// (`ThermalrightPanelDeviceTask.cs:589`, `:601`).
#[test]
fn a_stop_interrupts_a_wait_at_its_instant() {
    let clock = FakeClock::new();
    let stop = StopSignal::new();
    let second = Duration::from_secs(1);
    let backoff = Duration::from_secs(10);
    assert!(clock.wait(second, &stop));
    clock.stop_at(Duration::from_secs(3), &stop);
    assert!(clock.wait(second, &StopSignal::new()));
    assert!(!clock.wait(backoff, &stop));
    assert!(stop.is_stopped());
    assert!(!clock.wait(backoff, &stop));
    assert_eq!(clock.now(), Duration::from_secs(3));
    assert_eq!(clock.sleeps(), vec![second, second, backoff, backoff]);
}

#[test]
fn a_real_wait_ends_when_the_signal_is_raised() {
    assert!(!StopSignal::new().wait_timeout(Duration::from_millis(1)));
    let stop = StopSignal::new();
    let other = stop.clone();
    let started = std::time::Instant::now();
    let thread = std::thread::spawn(move || other.stop());
    assert!(stop.wait_timeout(Duration::from_secs(30)));
    assert!(started.elapsed() < Duration::from_secs(20));
    thread.join().unwrap();
}
