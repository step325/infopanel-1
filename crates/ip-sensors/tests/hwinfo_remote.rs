//! Remote PCs: the search, the losses and the names.

#![allow(clippy::unwrap_used)]

mod common;

use common::monitor::{LOCAL, monitor, now};
use common::{DEAD, pc, put_u32, rows};
use ip_sensors::hwinfo::{Connection, FakeSource, Monitor, PROBE_EVERY};

const CONNECTIONS_TSV: &str = include_str!("data/connections.tsv");

fn connected(monitor: &Monitor<FakeSource>) -> Vec<i32> {
    monitor
        .status()
        .connections
        .iter()
        .map(|c| c.remote)
        .collect()
}

#[test]
fn the_search_stops_at_the_first_missing_number() {
    let (source, store, mut monitor) = monitor();
    for remote in [LOCAL, 1, 3] {
        source.set(remote, pc("a", 1.0));
    }

    monitor.tick();

    assert_eq!(connected(&monitor), [LOCAL, 1]);
    assert_eq!(now(&store, 1), Some(1.0));
    assert_eq!(now(&store, 3), None);
}

#[test]
fn new_remotes_are_searched_every_five_ticks() {
    let (source, _, mut monitor) = monitor();
    source.set(LOCAL, pc("a", 1.0));
    monitor.tick();
    source.set(1, pc("b", 2.0));

    for _ in 1..PROBE_EVERY {
        monitor.tick();
        assert_eq!(connected(&monitor), [LOCAL]);
    }
    monitor.tick();

    assert_eq!(PROBE_EVERY, 5);
    assert_eq!(connected(&monitor), [LOCAL, 1]);
}

#[test]
fn a_dead_remote_is_skipped_and_the_search_goes_on() {
    let (source, _, mut monitor) = monitor();
    let mut dead = pc("a", 1.0);
    put_u32(&mut dead, 0, DEAD);
    source.set(LOCAL, pc("a", 1.0));
    source.set(1, dead);
    source.set(2, pc("c", 1.0));

    monitor.tick();

    assert_eq!(connected(&monitor), [LOCAL, 2]);
}

#[test]
fn a_remote_that_closes_leaves_the_others() {
    let (source, store, mut monitor) = monitor();
    for remote in [LOCAL, 1, 2] {
        source.set(remote, pc("a", 1.0));
    }
    monitor.tick();

    source.remove(1);
    monitor.tick();

    assert_eq!(connected(&monitor), [LOCAL, 2]);
    assert_eq!(now(&store, 1), None);
}

#[test]
fn losing_the_local_memory_removes_the_remotes() {
    let (source, store, mut monitor) = monitor();
    source.set(LOCAL, pc("a", 1.0));
    source.set(1, pc("b", 2.0));
    monitor.tick();

    source.remove(LOCAL);
    monitor.tick();

    assert!(connected(&monitor).is_empty());
    assert_eq!(now(&store, 1), None);
}

#[test]
fn oracle_connection_names() {
    let expected = rows(CONNECTIONS_TSV, "connection");
    let (source, _, mut monitor) = monitor();
    for row in &expected {
        let remote: i32 = row[1].parse().unwrap();
        // "-": the C# connection had no group, here a memory without groups.
        let mut bytes = pc(row[3], 1.0);
        if row[2] == "-" {
            put_u32(&mut bytes, 28, 0);
        }
        source.set(remote, bytes);
    }

    monitor.tick();

    let names: Vec<Connection> = monitor.status().connections;
    assert_eq!(names.len(), expected.len());
    for (connection, row) in names.iter().zip(expected) {
        assert_eq!(connection.remote.to_string(), row[1]);
        assert_eq!(connection.name, row[4], "group {:?}", row[3]);
    }
}
