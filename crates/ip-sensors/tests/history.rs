//! Graph history rules, deduced from reading InfoPanel/Drawing/GraphDraw.cs:84-195.

use std::sync::Arc;
use std::time::Duration;

use ip_sensors::{
    BlockKey, CAPACITY, DEFAULT_INTERVAL, History, HwInfoKey, Numbers, Reading, SensorId,
    SensorStore, Value,
};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn publish(store: &SensorStore, id: &SensorId, value: Value) {
    let block = match id {
        SensorId::Plugin(_) => BlockKey::Plugin("p".into()),
        _ => BlockKey::Libre,
    };
    let reading = Reading {
        name: "n".into(),
        kind: "Load".into(),
        unit: "%".into(),
        value,
    };
    store.publish(block, vec![(id.clone(), reading)]);
}

fn number(now: f64) -> Value {
    Value::Number(Numbers {
        now,
        min: 1.0,
        max: 99.0,
        average: Some(50.0),
    })
}

fn libre() -> SensorId {
    SensorId::Libre("/cpu/load".into())
}

#[test]
fn a_series_is_born_empty_when_first_read_and_takes_the_current_value() {
    let (history, store) = (History::new(DEFAULT_INTERVAL), SensorStore::new());
    publish(&store, &libre(), number(42.0));
    assert!(history.series(&libre()).is_empty());

    assert!(history.sample_if_due(ms(1001), &store.snapshot()));

    assert_eq!(history.series(&libre()), [42.0]);
}

#[test]
fn sampling_waits_for_more_than_the_interval() {
    let (history, store) = (History::new(DEFAULT_INTERVAL), SensorStore::new());
    let snapshot = store.snapshot();

    assert!(!history.sample_if_due(ms(1000), &snapshot));
    assert!(history.sample_if_due(ms(1001), &snapshot));
    assert!(!history.sample_if_due(ms(2001), &snapshot));
    assert!(history.sample_if_due(ms(2002), &snapshot));
}

#[test]
fn the_interval_can_change_and_zero_samples_at_every_millisecond() {
    let (history, store) = (History::new(DEFAULT_INTERVAL), SensorStore::new());

    history.set_interval(Duration::ZERO);

    assert!(history.sample_if_due(ms(1), &store.snapshot()));
    assert!(history.sample_if_due(ms(2), &store.snapshot()));
}

#[test]
fn only_the_newest_samples_are_kept() {
    let (history, store) = (History::new(Duration::ZERO), SensorStore::new());
    history.series(&libre());

    for n in 1..=CAPACITY as u64 + 10 {
        publish(&store, &libre(), number(n as f64));
        history.sample_if_due(ms(n), &store.snapshot());
    }

    let series = history.series(&libre());
    assert_eq!(CAPACITY, 4096);
    assert_eq!(series.len(), CAPACITY);
    assert_eq!(series.first(), Some(&11.0));
    assert_eq!(series.last(), Some(&4106.0));
}

#[test]
fn a_missing_hwinfo_or_libre_sensor_adds_zero() {
    let (history, store) = (History::new(DEFAULT_INTERVAL), SensorStore::new());
    let key = HwInfoKey {
        remote: -1,
        id: 1,
        instance: 0,
        entry: 1,
    };
    let ids = [SensorId::HwInfo(key), libre()];
    for id in &ids {
        history.series(id);
    }

    history.sample_if_due(ms(1001), &store.snapshot());

    for id in &ids {
        assert_eq!(history.series(id), [0.0]);
    }
}

#[test]
fn a_missing_textual_or_tabular_plugin_sensor_adds_nothing() {
    let (history, store) = (History::new(DEFAULT_INTERVAL), SensorStore::new());
    let missing = SensorId::Plugin("/p/missing".into());
    let text = SensorId::Plugin("/p/text".into());
    publish(&store, &text, Value::Text("12".into()));
    let table = SensorId::Plugin("/p/table".into());
    let tables = SensorStore::new();
    publish(&tables, &table, Value::Table(Arc::default()));
    history.series(&missing);
    history.series(&text);
    history.series(&table);

    history.sample_if_due(ms(1001), &store.snapshot());
    history.sample_if_due(ms(2002), &tables.snapshot());

    assert!(history.series(&missing).is_empty());
    assert!(history.series(&text).is_empty());
    assert!(history.series(&table).is_empty());
}

#[test]
fn a_missing_hwmon_sensor_adds_nothing_as_in_the_linux_port() {
    let (history, store) = (History::new(DEFAULT_INTERVAL), SensorStore::new());
    let id = SensorId::Hwmon("hwmon/v1/a/b/temp1".into());
    history.series(&id);

    history.sample_if_due(ms(1001), &store.snapshot());

    assert!(history.series(&id).is_empty());
}
