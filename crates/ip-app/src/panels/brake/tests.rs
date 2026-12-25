//! Two threads stopping the panels at once. The nearest tests are those of
//! `supervisor/tests.rs`, where one waits at a time.

use std::thread;
use std::time::{Duration, Instant};

use super::Brake;
use crate::logging::Log;

/// The end of the program waits long for a stuck panel: the end of the session, which
/// comes meanwhile, waits its own limit and no more.
#[test]
fn a_long_wait_does_not_hold_who_comes_meanwhile() {
    let brake = Brake::new(Log::silent());
    let stuck = |_: &ip_transport::StopSignal| thread::sleep(Duration::from_secs(20));
    assert!(brake.start("stuck", stuck).unwrap_or(false));
    let other = brake.clone();
    let long = thread::spawn(move || other.pull(Duration::from_secs(4)));
    thread::sleep(Duration::from_millis(200));
    let asked = Instant::now();
    brake.end();
    brake.pull(Duration::from_millis(300));
    let taken = asked.elapsed();
    assert!(taken < Duration::from_secs(1), "{taken:?}");
    assert!(taken >= Duration::from_millis(300), "{taken:?}");
    assert!(long.join().is_ok());
}
