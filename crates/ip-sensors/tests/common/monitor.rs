//! A monitor over a fake source, and the questions the tests ask its store.

use std::sync::Arc;

use ip_sensors::hwinfo::{FakeSource, Monitor};
use ip_sensors::{HwInfoKey, Reading, SensorId, SensorStore};

pub const LOCAL: i32 = HwInfoKey::LOCAL;

pub fn monitor() -> (FakeSource, Arc<SensorStore>, Monitor<FakeSource>) {
    let source = FakeSource::new();
    let store = Arc::new(SensorStore::new());
    let monitor = Monitor::new(source.clone(), Arc::clone(&store));
    (source, store, monitor)
}

/// The id of the reading that `common::pc` publishes on connection `remote`.
pub fn id(remote: i32) -> SensorId {
    SensorId::HwInfo(HwInfoKey {
        remote,
        id: 7,
        instance: 0,
        entry: 1,
    })
}

/// Current value of that reading.
pub fn now(store: &SensorStore, remote: i32) -> Option<f64> {
    store.snapshot().get(&id(remote)).and_then(Reading::now)
}
