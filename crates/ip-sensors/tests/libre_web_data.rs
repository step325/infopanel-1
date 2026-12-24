//! `Data` sensors, whose unit changed with commit 677a3a56 of LibreHardwareMonitor: from
//! GB (`SmallData`: MB) to bytes. The profiles save the identifiers and expect the units of
//! 0.9.7-pre742.

#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "common/web.rs"]
mod samples;

use ip_sensors::Value;
use samples::{COUNTERS, COUNTERS_BYTES, readings};

/// Identifier, kind, unit and current value.
fn rows(body: &str) -> Vec<(String, String, String, f64)> {
    let row = |(id, reading): (String, ip_sensors::Reading)| {
        let Value::Number(n) = reading.value else {
            panic!("not a number: {id}");
        };
        (
            id,
            reading.kind.to_string(),
            reading.unit.to_string(),
            n.now,
        )
    };
    readings(body).into_iter().map(row).collect()
}

fn expected() -> Vec<(String, String, String, f64)> {
    [
        ("/ram/data/0", "Data", "GB", 12.5),
        ("/ram/data/1", "Data", "GB", 19.25),
        ("/gpu-nvidia/0/smalldata/1", "SmallData", "", 2048.5),
        ("/gpu-nvidia/0/smalldata/3", "SmallData", "", 0.5),
        // Data Read and Data Written: that build counts them in whole GiB.
        ("/nvme/0/data/21", "Data", "GB", 1234.0),
        ("/nvme/0/data/22", "Data", "GB", 20000.0),
        // The space of a disk is in decimal gigabytes in that build: observed with its
        // converter.
        ("/nvme/0/data/31", "Data", "GB", 250.0),
        ("/nvme/0/data/32", "Data", "GB", f64::from(1_000.204_9_f32)),
        (
            "/nic/%7B8A1F-guid%7D/data/2",
            "Data",
            "GB",
            0.000_488_281_25,
        ),
    ]
    .map(|(id, kind, unit, now)| (id.to_owned(), kind.to_owned(), unit.to_owned(), now))
    .to_vec()
}

#[test]
fn the_build_of_the_profiles_is_read_as_it_is() {
    assert_eq!(rows(COUNTERS), expected());
}

/// A later build rounds the bytes of a disk to a float before they can be turned back into
/// gigabytes: the last bit of the result can differ.
fn close(got: f64, expected: f64) -> bool {
    (got - expected).abs() <= expected.abs() * f64::from(f32::EPSILON)
}

/// Value, minimum and maximum of a reading.
fn numbers(reading: &ip_sensors::Reading) -> [f64; 3] {
    match reading.value {
        Value::Number(n) => [n.now, n.min, n.max],
        ref other => panic!("not a number: {other:?}"),
    }
}

/// Same names, identifiers, units and numbers, minimum and maximum included.
#[test]
fn a_later_build_that_counts_bytes_reads_like_the_build_of_the_profiles() {
    let (got, expected) = (rows(COUNTERS_BYTES), expected());
    assert_eq!(got.len(), expected.len());
    for (got, expected) in got.iter().zip(&expected) {
        assert_eq!(
            (&got.0, &got.1, &got.2),
            (&expected.0, &expected.1, &expected.2)
        );
        assert!(close(got.3, expected.3), "{got:?} is not {expected:?}");
    }

    let pairs = readings(COUNTERS_BYTES).into_iter().zip(readings(COUNTERS));
    for ((id, later), (same, profiles)) in pairs {
        assert_eq!((&id, &later.name), (&same, &profiles.name));
        let close = numbers(&later)
            .into_iter()
            .zip(numbers(&profiles))
            .all(|(got, expected)| close(got, expected));
        assert!(close, "{id}: {later:?} is not {profiles:?}");
    }
}

/// The text shows the same unit in both builds: only the number tells them apart.
#[test]
fn bytes_are_recognised_from_a_single_sensor_shown_in_gigabytes() {
    let body = r#"{"Version":"0.9.7","Children":[{"HardwareId":"/ram",
        "ImageURL":"images_icon/ram.png","Children":[{"SensorId":"/ram/data/0","Type":"Data",
        "Value":"16,0 GB","RawValue":17179869184}]}]}"#;

    assert_eq!(rows(body)[0].3, 16.0);
}
