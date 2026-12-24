//! The reading store: lookup, snapshots, removal. Behaviour deduced from analysis 04,
//! sections 3.2 (defects 2 and 3), 3.5 and 6.2.

use std::sync::Arc;
use std::thread;

use ip_sensors::{BlockKey, HwInfoKey, Numbers, Reading, SensorId, SensorStore, Value};

fn hw(remote: i32, entry: u32) -> SensorId {
    SensorId::HwInfo(HwInfoKey {
        remote,
        id: 1,
        instance: 0,
        entry,
    })
}

fn reading(now: f64) -> Reading {
    let numbers = Numbers {
        now,
        min: now,
        max: now,
        average: None,
    };
    Reading {
        name: "n".into(),
        kind: "Temperature".into(),
        unit: "C".into(),
        value: Value::Number(numbers),
    }
}

fn now_of(store: &SensorStore, id: &SensorId) -> Option<f64> {
    store.snapshot().get(id).and_then(Reading::now)
}

#[test]
fn readings_are_found_by_identity_in_every_source() {
    let store = SensorStore::new();
    let ids = [
        (BlockKey::HwInfo(-1), hw(-1, 1)),
        (BlockKey::Libre, SensorId::Libre("/amdcpu/0/load/0".into())),
        (
            BlockKey::Plugin("p".into()),
            SensorId::Plugin("/p/c/e".into()),
        ),
        (
            BlockKey::Hwmon,
            SensorId::Hwmon("hwmon/v1/a/b/temp1".into()),
        ),
    ];
    for (i, (block, id)) in ids.iter().enumerate() {
        store.publish(block.clone(), vec![(id.clone(), reading(i as f64))]);
    }

    for (i, (_, id)) in ids.iter().enumerate() {
        assert_eq!(now_of(&store, id), Some(i as f64));
    }
    assert_eq!(now_of(&store, &SensorId::Libre("/p/c/e".into())), None);
}

#[test]
fn publishing_again_drops_what_vanished() {
    let store = SensorStore::new();
    store.publish(BlockKey::HwInfo(-1), vec![(hw(-1, 1), reading(1.0))]);

    store.publish(BlockKey::HwInfo(-1), vec![(hw(-1, 2), reading(2.0))]);

    assert_eq!(now_of(&store, &hw(-1, 1)), None);
    assert_eq!(now_of(&store, &hw(-1, 2)), Some(2.0));
}

#[test]
fn a_repeated_id_keeps_its_place_and_the_last_reading() {
    let store = SensorStore::new();
    let entries = vec![
        (hw(-1, 1), reading(1.0)),
        (hw(-1, 2), reading(2.0)),
        (hw(-1, 1), reading(3.0)),
    ];

    store.publish(BlockKey::HwInfo(-1), entries);

    let snapshot = store.snapshot();
    let order: Vec<_> = snapshot
        .block(&BlockKey::HwInfo(-1))
        .map(|(id, r)| (id.clone(), r.now()))
        .collect();
    assert_eq!(order, [(hw(-1, 1), Some(3.0)), (hw(-1, 2), Some(2.0))]);
}

#[test]
fn losing_the_local_hwinfo_drops_the_remotes_and_the_availability() {
    let store = SensorStore::new();
    let libre = SensorId::Libre("l".into());
    store.publish(BlockKey::HwInfo(-1), vec![(hw(-1, 1), reading(1.0))]);
    store.publish(BlockKey::HwInfo(1), vec![(hw(1, 1), reading(1.0))]);
    store.publish(BlockKey::Libre, vec![(libre.clone(), reading(1.0))]);
    assert!(store.snapshot().hwinfo_available());

    store.remove(&BlockKey::HwInfo(-1));

    assert!(!store.snapshot().hwinfo_available());
    assert_eq!(now_of(&store, &hw(1, 1)), None);
    assert_eq!(now_of(&store, &libre), Some(1.0));
}

#[test]
fn losing_a_remote_or_a_plugin_keeps_the_rest() {
    let store = SensorStore::new();
    let plugin = SensorId::Plugin("/a/b".into());
    store.publish(BlockKey::HwInfo(-1), vec![(hw(-1, 1), reading(1.0))]);
    store.publish(BlockKey::HwInfo(1), vec![(hw(1, 1), reading(1.0))]);
    store.publish(
        BlockKey::Plugin("a".into()),
        vec![(plugin.clone(), reading(1.0))],
    );

    store.remove(&BlockKey::HwInfo(1));
    store.remove(&BlockKey::Plugin("a".into()));

    assert_eq!(now_of(&store, &hw(1, 1)), None);
    assert_eq!(now_of(&store, &plugin), None);
    assert_eq!(now_of(&store, &hw(-1, 1)), Some(1.0));
}

#[test]
fn a_snapshot_does_not_change_under_the_reader() {
    let store = SensorStore::new();
    store.publish(BlockKey::HwInfo(-1), vec![(hw(-1, 1), reading(1.0))]);
    let frame = store.snapshot();

    store.publish(BlockKey::HwInfo(-1), vec![(hw(-1, 1), reading(2.0))]);

    assert_eq!(frame.get(&hw(-1, 1)).and_then(Reading::now), Some(1.0));
    assert_eq!(now_of(&store, &hw(-1, 1)), Some(2.0));
}

#[test]
fn readers_on_other_threads_never_see_half_a_publication() {
    let store = Arc::new(SensorStore::new());
    let writer = {
        let store = Arc::clone(&store);
        thread::spawn(move || {
            for n in 0..2_000 {
                let value = f64::from(n);
                let entries = vec![(hw(-1, 1), reading(value)), (hw(-1, 2), reading(value))];
                store.publish(BlockKey::HwInfo(-1), entries);
            }
        })
    };

    while !writer.is_finished() {
        let snapshot = store.snapshot();
        let first = snapshot.get(&hw(-1, 1)).and_then(Reading::now);
        assert_eq!(first, snapshot.get(&hw(-1, 2)).and_then(Reading::now));
    }
    writer.join().unwrap();
}
