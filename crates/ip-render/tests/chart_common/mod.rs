//! Sensors and histories for the tests of the charts and tables.

#![allow(dead_code, clippy::unwrap_used)]

use std::sync::Arc;
use std::time::Duration;

use ip_sensors::{BlockKey, History, Numbers, Reading, SensorId, SensorStore, Snapshot, Value};

pub const INTERVAL: Duration = Duration::from_millis(1000);

pub fn id(name: &str) -> SensorId {
    SensorId::Plugin(name.into())
}

pub fn reading(value: Value) -> Reading {
    Reading {
        name: "".into(),
        kind: "".into(),
        unit: "".into(),
        value,
    }
}

pub fn number(now: f64) -> Value {
    Value::Number(Numbers {
        now,
        min: now,
        max: now,
        average: None,
    })
}

pub fn snapshot(values: impl IntoIterator<Item = (String, Value)>) -> Arc<Snapshot> {
    let store = SensorStore::new();
    let entries = values
        .into_iter()
        .map(|(name, value)| (id(&name), reading(value)))
        .collect();
    store.publish(BlockKey::Plugin("test".into()), entries);
    store.snapshot()
}

/// A history holding these samples, oldest first, which is never due again.
pub fn history(series: &[(&str, &[f64])]) -> History {
    let history = History::new(INTERVAL);
    for (name, _) in series {
        history.series(&id(name));
    }
    let longest = series.iter().map(|(_, samples)| samples.len()).max();
    for step in 0..longest.unwrap_or(0) {
        let values = series.iter().filter_map(|(name, samples)| {
            let sample = *samples.get(step)?;
            Some((name.to_string(), number(sample)))
        });
        let at = (INTERVAL + Duration::from_millis(1)) * (step as u32 + 1);
        assert!(history.sample_if_due(at, &snapshot(values)));
    }
    history.set_interval(Duration::MAX);
    history
}
