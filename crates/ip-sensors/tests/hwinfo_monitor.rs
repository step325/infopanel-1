//! The connection to the local PC, driven tick by tick: expectations deduced from
//! analysis 04, sections 3.2 and 6.3.

#![allow(clippy::unwrap_used)]

mod common;

use common::monitor::{LOCAL, id, monitor, now};
use common::{DEAD, GROUP, HEADER, LIVE, pc, put_u32};
use ip_sensors::hwinfo::{
    LayoutError, MAX_BAD_ROUNDS, OpenError, POLL_INTERVAL, RETRY_DELAY, ReadError, Region,
};
use std::time::Duration;

fn dead() -> Vec<u8> {
    let mut bytes = pc("a", 1.0);
    put_u32(&mut bytes, 0, DEAD);
    bytes
}

fn unreadable() -> Vec<u8> {
    let mut bytes = pc("a", 9.0);
    put_u32(&mut bytes, 36, 8);
    bytes
}

#[test]
fn the_cadence_is_the_one_of_the_c_sharp_program() {
    assert_eq!(POLL_INTERVAL, Duration::from_millis(500));
    // C#: the 500 ms timer is stopped for 1000 ms after a failed open.
    assert_eq!(RETRY_DELAY, Duration::from_millis(1500));
}

#[test]
fn without_hwinfo_nothing_is_published_and_the_retry_comes_later() {
    let (_, store, mut monitor) = monitor();

    assert_eq!(monitor.tick(), RETRY_DELAY);

    assert!(!store.snapshot().hwinfo_available());
    assert!(monitor.status().connections.is_empty());
    let missing = ReadError::Open(OpenError::Missing);
    assert_eq!(monitor.status().local_error, Some(missing));
}

#[test]
fn readings_are_published_at_the_first_tick_and_refreshed_at_the_next() {
    let (source, store, mut monitor) = monitor();
    source.set(LOCAL, pc("a", 1.0));

    assert_eq!(monitor.tick(), POLL_INTERVAL);
    assert_eq!(now(&store, LOCAL), Some(1.0));

    source.set(LOCAL, pc("a", 2.0));
    assert_eq!(monitor.tick(), POLL_INTERVAL);
    assert_eq!(now(&store, LOCAL), Some(2.0));
    assert_eq!(monitor.status().local_error, None);
}

/// Deviation from C#, which keeps the unit and name of the first read.
#[test]
fn a_unit_changed_while_connected_is_taken_with_its_value() {
    let (source, store, mut monitor) = monitor();
    source.set(LOCAL, pc("a", 45.0));
    monitor.tick();

    let mut changed = pc("a", 113.0);
    changed[HEADER + GROUP + 268] = b'F';
    source.set(LOCAL, changed);
    monitor.tick();

    let snapshot = store.snapshot();
    let reading = snapshot.get(&id(LOCAL)).unwrap();
    assert_eq!((&*reading.unit, reading.now()), ("F", Some(113.0)));
}

#[test]
fn hwinfo_closing_and_starting_again_is_followed() {
    let (source, store, mut monitor) = monitor();
    source.set(LOCAL, pc("a", 1.0));
    monitor.tick();

    source.remove(LOCAL);
    assert_eq!(monitor.tick(), POLL_INTERVAL);
    assert!(!store.snapshot().hwinfo_available());
    assert_eq!(monitor.tick(), RETRY_DELAY);

    source.set(LOCAL, pc("a", 3.0));
    assert_eq!(monitor.tick(), POLL_INTERVAL);
    assert_eq!(now(&store, LOCAL), Some(3.0));
}

#[test]
fn dead_memory_is_dropped_and_never_connected() {
    let (source, store, mut monitor) = monitor();
    source.set(LOCAL, pc("a", 1.0));
    monitor.tick();

    source.set(LOCAL, dead());
    monitor.tick();
    assert!(!store.snapshot().hwinfo_available());

    assert_eq!(monitor.tick(), RETRY_DELAY);
    assert!(!store.snapshot().hwinfo_available());
    let dead = ReadError::Layout(LayoutError::Dead);
    assert_eq!(monitor.status().local_error, Some(dead));
}

#[test]
fn memory_not_filled_yet_connects_and_fills_up_later() {
    let (source, store, mut monitor) = monitor();
    let mut empty = vec![0; HEADER];
    put_u32(&mut empty, 0, LIVE);
    source.set(LOCAL, empty);

    monitor.tick();
    assert!(store.snapshot().hwinfo_available());
    assert_eq!(now(&store, LOCAL), None);

    source.set(LOCAL, pc("a", 1.0));
    monitor.tick();
    assert_eq!(now(&store, LOCAL), Some(1.0));
}

#[test]
fn unreadable_memory_is_not_connected_until_it_reads() {
    let (source, store, mut monitor) = monitor();
    source.set(LOCAL, unreadable());

    assert_eq!(monitor.tick(), RETRY_DELAY);
    assert!(!store.snapshot().hwinfo_available());
    let strange = ReadError::Layout(LayoutError::StrideTooSmall {
        region: Region::Readings,
        stride: 8,
    });
    assert_eq!(monitor.status().local_error, Some(strange));

    source.set(LOCAL, pc("a", 1.0));
    monitor.tick();
    assert_eq!(now(&store, LOCAL), Some(1.0));
    assert_eq!(monitor.status().local_error, None);
}

#[test]
fn a_connected_memory_gone_bad_keeps_the_last_values_for_a_while() {
    let (source, store, mut monitor) = monitor();
    source.set(LOCAL, pc("a", 1.0));
    monitor.tick();
    source.set(LOCAL, unreadable());

    for _ in 1..MAX_BAD_ROUNDS {
        monitor.tick();
        assert_eq!(now(&store, LOCAL), Some(1.0));
    }
    monitor.tick();

    assert!(!store.snapshot().hwinfo_available());
}

#[test]
fn a_refused_open_is_reported() {
    let (source, _, mut monitor) = monitor();
    source.fail(LOCAL, 5);

    monitor.tick();

    let refused = ReadError::Open(OpenError::Failed(5));
    assert_eq!(monitor.status().local_error, Some(refused));
}

/// The sensor tree groups the readings under these (`HwInfoSensors.xaml.cs`); the names
/// are those the C# reader found in the same block (oracle).
#[test]
fn the_names_of_the_sensor_groups_are_told_with_the_connections() {
    let (source, _, mut monitor) = monitor();
    source.set(LOCAL, common::SAMPLE.to_vec());

    monitor.tick();

    let told = monitor.status().groups;
    let expected = common::rows(common::SAMPLE_TSV, "group");
    assert!(!expected.is_empty());
    assert_eq!(told.len(), expected.len());
    for (group, row) in told.iter().zip(expected) {
        let ids = [group.id, group.instance].map(|id| id.to_string());
        assert_eq!(group.remote, LOCAL);
        assert_eq!(ids, [row[2], row[3]]);
        assert_eq!(&*group.name, row[4]);
    }
    source.remove(LOCAL);
    monitor.tick();
    assert!(monitor.status().groups.is_empty());
}
