//! The connection to the local PC, driven tick by tick: expectations deduced from
//! analysis 04, sections 3.2 and 6.3.

#![allow(clippy::unwrap_used)]

mod common;

use common::monitor::{LOCAL, monitor, now};
use common::{DEAD, HEADER, LIVE, pc, put_u32};
use ip_sensors::hwinfo::{MAX_BAD_ROUNDS, OpenError, POLL_INTERVAL, RETRY_DELAY};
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
    assert_eq!(monitor.status().local_error, Some(OpenError::Missing));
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

    source.set(LOCAL, pc("a", 1.0));
    monitor.tick();
    assert_eq!(now(&store, LOCAL), Some(1.0));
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

    assert_eq!(monitor.status().local_error, Some(OpenError::Failed(5)));
}
