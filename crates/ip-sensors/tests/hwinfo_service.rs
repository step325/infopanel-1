//! The loop and its thread, with a fake clock and a fake source.

#![allow(clippy::unwrap_used)]

mod common;

use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use common::monitor::{LOCAL, monitor, now};
use common::pc;
use ip_sensors::SensorStore;
use ip_sensors::hwinfo::{
    FakeSource, HwInfoService, MemorySource, OpenError, POLL_INTERVAL, Pause, RETRY_DELAY,
    ServiceError, run,
};

const PATIENCE: Duration = Duration::from_secs(5);

/// A clock that does not wait: it records each delay and then lets one thing happen.
struct Script {
    delays: Vec<Duration>,
    steps: Vec<Box<dyn FnOnce()>>,
}

impl Pause for Script {
    fn pause(&mut self, delay: Duration) -> bool {
        self.delays.push(delay);
        if self.steps.is_empty() {
            return false;
        }
        (self.steps.remove(0))();
        true
    }
}

#[test]
fn the_loop_follows_hwinfo_and_clears_the_store_when_told_to_stop() {
    let (source, store, mut monitor) = monitor();
    let (start, close, restart) = (source.clone(), source.clone(), source.clone());
    let seen = Arc::clone(&store);
    let mut clock = Script {
        delays: Vec::new(),
        steps: vec![
            Box::new(move || start.set(LOCAL, pc("a", 1.0))),
            Box::new(move || close.remove(LOCAL)),
            Box::new(|| {}),
            Box::new(move || restart.set(LOCAL, pc("a", 2.0))),
            Box::new(move || assert_eq!(now(&seen, LOCAL), Some(2.0))),
        ],
    };

    run(&mut monitor, &mut clock);

    let (poll, retry) = (POLL_INTERVAL, RETRY_DELAY);
    assert_eq!(clock.delays, [retry, poll, poll, retry, poll, poll]);
    assert!(!store.snapshot().hwinfo_available());
    assert!(monitor.status().connections.is_empty());
}

fn wait_for(what: impl Fn() -> bool) {
    let start = Instant::now();
    while !what() {
        assert!(start.elapsed() < PATIENCE, "timed out");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_started_service_publishes_and_stops_cleanly() {
    let source = FakeSource::new();
    source.set(LOCAL, pc("a", 1.0));
    let store = Arc::new(SensorStore::new());

    let service = HwInfoService::start(source, Arc::clone(&store)).unwrap();
    wait_for(|| !service.status().connections.is_empty());
    assert_eq!(now(&store, LOCAL), Some(1.0));
    let asked = Instant::now();
    service.stop(PATIENCE).unwrap();

    assert!(asked.elapsed() < PATIENCE);
    assert!(!store.snapshot().hwinfo_available());
}

#[test]
fn dropping_the_service_stops_it() {
    let source = FakeSource::new();
    source.set(LOCAL, pc("a", 1.0));
    let store = Arc::new(SensorStore::new());
    let service = HwInfoService::start(source, Arc::clone(&store)).unwrap();
    wait_for(|| store.snapshot().hwinfo_available());

    drop(service);

    assert!(!store.snapshot().hwinfo_available());
}

/// A source whose first open hangs until the test lets it go.
struct Stuck {
    entered: mpsc::Sender<()>,
    release: mpsc::Receiver<()>,
}

impl MemorySource for Stuck {
    type Memory = <FakeSource as MemorySource>::Memory;

    fn open(&mut self, _: i32) -> Result<Self::Memory, OpenError> {
        let _ = self.entered.send(());
        let _ = self.release.recv();
        Err(OpenError::Missing)
    }
}

#[test]
fn stopping_a_stuck_service_gives_up_at_the_time_limit() {
    let (entered, is_in) = mpsc::channel();
    let (release, hold) = mpsc::channel();
    let source = Stuck {
        entered,
        release: hold,
    };
    let service = HwInfoService::start(source, Arc::new(SensorStore::new())).unwrap();
    is_in.recv_timeout(PATIENCE).unwrap();

    let result = service.stop(Duration::from_millis(50));

    assert!(matches!(result, Err(ServiceError::Timeout)));
    drop(release);
}
