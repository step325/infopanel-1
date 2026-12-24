//! A service pointed at a fake server, with short waits.
// Each test binary uses only part of this module.
#![allow(dead_code)]

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ip_sensors::libre::web::{WebService, WebSource, WebStatus, WebTimings};
use ip_sensors::{BlockKey, SensorStore};

pub const PATIENCE: Duration = Duration::from_secs(10);

pub fn timings() -> WebTimings {
    WebTimings {
        interval: Duration::from_millis(20),
        timeout: Duration::from_millis(500),
        retry_first: Duration::from_millis(10),
        retry_max: Duration::from_millis(40),
    }
}

pub fn at(port: u16) -> WebSource {
    WebSource::new("127.0.0.1", port).unwrap()
}

pub fn started(source: WebSource) -> (WebService, Arc<SensorStore>) {
    let store = Arc::new(SensorStore::new());
    let service = WebService::start_with(source, Arc::clone(&store), timings()).unwrap();
    (service, store)
}

pub fn count(store: &SensorStore) -> usize {
    store.snapshot().block(&BlockKey::Libre).count()
}

pub fn until(service: &WebService, met: impl Fn(&WebStatus) -> bool) {
    let start = Instant::now();
    while !met(&service.status()) {
        assert!(start.elapsed() < PATIENCE, "{:?}", service.status());
        thread::sleep(Duration::from_millis(5));
    }
}
