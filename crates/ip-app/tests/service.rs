//! The background services (`BackgroundTask.cs`), with a time limit on the stop.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use ip_app::service::{Service, ServiceError};

const LIMIT: Duration = Duration::from_secs(5);

#[test]
fn a_second_start_does_nothing_and_a_stop_ends_the_body() {
    let runs = Arc::new(AtomicU32::new(0));
    let mut service = Service::new("counter");
    let body = |runs: Arc<AtomicU32>| {
        move |cancel: ip_app::service::Cancel| {
            runs.fetch_add(1, Ordering::SeqCst);
            while !cancel.wait(Duration::from_secs(60)) {}
        }
    };
    assert!(service.start(body(runs.clone())).unwrap());
    assert!(!service.start(body(runs.clone())).unwrap());
    assert!(service.is_running());
    let started = Instant::now();
    service.stop(LIMIT).unwrap();
    assert!(started.elapsed() < LIMIT);
    assert!(!service.is_running());
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    service.stop(LIMIT).unwrap();
}

#[test]
fn a_body_that_does_not_end_is_left_after_the_limit() {
    let (release, held) = channel::<()>();
    let mut service = Service::new("stuck");
    service
        .start(move |_| assert!(held.recv().is_err()))
        .unwrap();
    let limit = Duration::from_millis(100);
    let error = service.stop(limit).unwrap_err();
    assert_eq!(error, ServiceError::Timeout("stuck"));
    drop(release);
}

#[test]
fn a_service_that_ended_by_itself_can_be_started_again() {
    let (done, ended) = channel();
    let mut service = Service::new("short");
    let again = done.clone();
    service.start(move |_| done.send(()).unwrap()).unwrap();
    ended.recv_timeout(LIMIT).unwrap();
    let started = Instant::now();
    while service.is_running() {
        assert!(started.elapsed() < LIMIT);
    }
    assert!(service.start(move |_| again.send(()).unwrap()).unwrap());
    ended.recv_timeout(LIMIT).unwrap();
}

#[test]
fn a_body_that_panics_is_reported_at_the_stop() {
    let mut service = Service::new("broken");
    service.start(|_| panic!("on purpose")).unwrap();
    assert_eq!(service.stop(LIMIT), Err(ServiceError::Died("broken")));
}
