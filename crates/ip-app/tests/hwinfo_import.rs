//! The HWiNFO sensors of an imported profile found again by name
//! (`SharedModel.ImportProfile`), against the block and the answers of the C# reader
//! kept by ip-sensors. A file of its own: `tests/rebind.rs` of ip-store, the nearest,
//! has sensors made by hand and no reader.
// Test helpers may unwrap too; clippy.toml only covers the bodies of #[test] functions.
#![allow(clippy::unwrap_used)]

use ip_model::{DisplayItem, SensorBinding, SensorItem, SensorType};
use ip_sensors::hwinfo::{CodePage, parse};
use ip_sensors::{BlockKey, HwInfoKey, SensorStore};

const SAMPLE: &[u8] = include_bytes!("../../ip-sensors/tests/data/hwinfo_sample.bin");
/// What the C# program stored from that block and answered for saved bindings (observed).
const ANSWERS: &str = include_str!("../../ip-sensors/tests/data/hwinfo_sample.tsv");

fn saved(row: &[&str]) -> DisplayItem {
    let number = |at: usize| row[at].parse::<u32>().unwrap();
    DisplayItem::Sensor(SensorItem {
        binding: SensorBinding {
            sensor_type: SensorType::HwInfo,
            hw_info_remote_index: row[1].parse().unwrap(),
            id: number(2),
            instance: number(3),
            entry_id: number(4),
            sensor_name: row[5].to_owned(),
            ..SensorBinding::default()
        },
        ..SensorItem::default()
    })
}

#[test]
fn an_imported_sensor_is_bound_by_name_as_the_original_binds_it() {
    let store = SensorStore::new();
    let layout = parse(SAMPLE, CodePage::default()).unwrap();
    store.publish(
        BlockKey::HwInfo(HwInfoKey::LOCAL),
        layout.entries(HwInfoKey::LOCAL),
    );
    let snapshot = store.snapshot();
    let rows: Vec<Vec<&str>> = ANSWERS
        .lines()
        .map(|line| line.split('\t').collect())
        .filter(|row: &Vec<&str>| row[0] == "relink")
        .collect();
    assert!(rows.len() > 4);

    for row in rows {
        let mut items = [saved(&row)];
        ip_app::rebind_imported(&mut items, &snapshot);
        let DisplayItem::Sensor(found) = &items[0] else {
            panic!("still a sensor");
        };
        let ids = [
            found.binding.id,
            found.binding.instance,
            found.binding.entry_id,
        ];
        let expected = [6, 7, 8].map(|at| row[at].parse::<u32>().unwrap());
        assert_eq!(ids, expected, "name {}", row[5]);
    }
}
