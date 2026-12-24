//! The readings one run of the helper publishes.

#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "common/libre.rs"]
mod recorded;

use std::sync::Arc;

use ip_sensors::{Numbers, SensorId};
use recorded::{fed, line, numbers, published};

#[test]
fn readings_keep_identifier_name_kind_unit_and_catalog_order() {
    let (_, store) = fed(&[line(0), line(1), line(2)]);

    let readings = published(&store);

    let got: Vec<_> = readings
        .iter()
        .map(|(id, r)| (id.as_str(), &*r.name, &*r.kind, &*r.unit))
        .collect();
    let expected = [
        ("/lpc/it8688e/0/fan/0", "Fan #1", "Fan", "RPM"),
        (
            "/amdcpu/0/temperature/2",
            "Core (Tctl/Tdie)",
            "Temperature",
            "°C",
        ),
        ("/amdcpu/0/load/0", "CPU Total", "Load", "%"),
    ];
    assert_eq!(got, expected);
}

/// C#: `Value ?? 0`, `Min ?? 0`, `Max ?? 0`, and no average.
#[test]
fn a_missing_number_reads_as_zero_and_there_is_no_average() {
    let (_, store) = fed(&[line(0), line(1), line(2)]);

    let readings = published(&store);

    let zero = Numbers {
        now: 0.0,
        min: 0.0,
        max: 0.0,
        average: None,
    };
    assert_eq!(numbers(&readings[2].1), zero);
    assert_eq!(numbers(&readings[1].1).now, 61.625);
    assert_eq!(numbers(&readings[1].1).min, f64::from(40.1_f32));
    assert_eq!(numbers(&readings[1].1).max, 83.25);
}

#[test]
fn values_of_another_generation_are_dropped() {
    let (_, store) = fed(&[line(0), line(1), line(2), line(4)]);
    assert_eq!(published(&store).len(), 3);
    assert_eq!(numbers(&published(&store)[0].1).now, 1150.0);
}

#[test]
fn a_new_catalog_takes_away_the_sensors_that_vanished() {
    let (session, store) = fed(&[line(0), line(1), line(2), line(3), line(4)]);

    let ids: Vec<_> = published(&store).into_iter().map(|(id, _)| id).collect();

    assert_eq!(ids, ["/amdcpu/0/temperature/2", "/amdcpu/0/load/0"]);
    assert_eq!(session.catalog().unwrap().generation, 2);
}

#[test]
fn the_catalog_keeps_the_hardware_tree() {
    let (session, _) = fed(&[line(0), line(1)]);

    let catalog = session.catalog().unwrap();

    let chip = &catalog.hardware[1];
    assert_eq!((&*chip.id, &*chip.kind), ("/lpc/it8688e/0", "SuperIO"));
    assert_eq!(chip.parent, Some(0));
    assert_eq!(catalog.sensors[0].hardware, 1);
    assert_eq!(catalog.sensors[1].index, 2);
}

#[test]
fn nothing_is_taken_before_hello() {
    let (session, store) = fed(&[line(1), line(2)]);

    assert!(session.catalog().is_none());
    assert!(published(&store).is_empty());
}

#[test]
fn entries_that_point_outside_the_catalog_are_skipped() {
    let values = r#"{"t":"values","gen":1,"v":[[9,1,1,1],[1,5,5,5]]}"#;

    let (_, store) = fed(&[line(0), line(1), values]);

    let readings = published(&store);
    assert_eq!(readings.len(), 1);
    assert_eq!(&*readings[0].1.name, "Core (Tctl/Tdie)");
}

#[test]
fn a_block_published_by_a_session_is_shared_with_readers() {
    let (_, store) = fed(&[line(0), line(1), line(2)]);
    let id = SensorId::Libre(Arc::from("/amdcpu/0/load/0"));
    assert!(store.snapshot().get(&id).is_some());
}
