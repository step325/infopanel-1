//! Everything expected here was observed: the C# reader ran on the same block (oracle).

// Test helpers may unwrap too; clippy.toml only covers the bodies of #[test] functions.
#![allow(clippy::unwrap_used)]

mod common;

use common::{SAMPLE, SAMPLE_TSV, rows};
use ip_sensors::hwinfo::{CodePage, Header, Layout, LayoutError, parse};
use ip_sensors::{BlockKey, HwInfoKey, SensorId, SensorStore, Value, relink_hwinfo};

fn sample() -> Layout {
    parse(SAMPLE, CodePage::default()).unwrap()
}

fn number(text: &str) -> u32 {
    text.parse().unwrap()
}

#[test]
fn oracle_groups_are_read_with_header_stride() {
    let layout = sample();
    let expected = rows(SAMPLE_TSV, "group");

    assert_eq!(layout.sensors.len(), expected.len());
    for (sensor, row) in layout.sensors.iter().zip(expected) {
        assert_eq!(
            (sensor.id, sensor.instance),
            (number(row[2]), number(row[3]))
        );
        assert_eq!(&*sensor.name_default, row[4]);
        assert_eq!(&*sensor.name_custom, row[5]);
    }
}

#[test]
fn oracle_readings_keep_keys_order_names_units_and_values() {
    let entries = sample().entries(HwInfoKey::LOCAL);
    let expected = rows(SAMPLE_TSV, "reading");

    assert_eq!(entries.len(), expected.len());
    for ((id, reading), row) in entries.iter().zip(expected) {
        let key = HwInfoKey {
            remote: row[1].parse().unwrap(),
            id: number(row[2]),
            instance: number(row[3]),
            entry: number(row[4]),
        };
        assert_eq!(id, &SensorId::HwInfo(key));
        assert_eq!([&*reading.kind, &*reading.name], [row[5], row[6]]);
        assert_eq!(&*reading.unit, row[8], "unit of {}", row[6]);
        let Value::Number(numbers) = &reading.value else {
            panic!("HWiNFO readings are numbers");
        };
        let values: Vec<f64> = row[9..13].iter().map(|v| v.parse().unwrap()).collect();
        let average = numbers.average.unwrap();
        assert_eq!([numbers.now, numbers.min, numbers.max, average], values[..]);
    }
}

#[test]
fn oracle_custom_names_of_the_readings_are_parsed() {
    let layout = sample();

    for row in rows(SAMPLE_TSV, "reading") {
        let found = layout.readings.iter().any(|r| &*r.name_custom == row[7]);
        assert!(found, "custom name {}", row[7]);
    }
}

#[test]
fn oracle_only_the_dead_signature_is_rejected() {
    for row in rows(SAMPLE_TSV, "alive") {
        let mut block = SAMPLE.to_vec();
        for (i, byte) in block[..4].iter_mut().enumerate() {
            *byte = u8::from_str_radix(&row[1][i * 2..i * 2 + 2], 16).unwrap();
        }
        let dead = Header::parse(&block) == Err(LayoutError::Dead);
        assert_eq!(dead, row[2] == "False", "signature {}", row[1]);
    }
}

#[test]
fn oracle_relink_by_name_matches_the_import() {
    let store = SensorStore::new();
    let entries = sample().entries(HwInfoKey::LOCAL);
    store.publish(BlockKey::HwInfo(HwInfoKey::LOCAL), entries);
    let snapshot = store.snapshot();

    for row in rows(SAMPLE_TSV, "relink") {
        let key = HwInfoKey {
            remote: row[1].parse().unwrap(),
            id: number(row[2]),
            instance: number(row[3]),
            entry: number(row[4]),
        };
        let relinked = relink_hwinfo(&snapshot, key, row[5]).unwrap_or(key);
        let expected = [number(row[6]), number(row[7]), number(row[8])];
        assert_eq!(
            [relinked.id, relinked.instance, relinked.entry],
            expected,
            "name {}",
            row[5]
        );
        assert_eq!(relinked.remote, key.remote);
    }
}
