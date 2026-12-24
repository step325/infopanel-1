//! `SharedModel.ImportProfile`, the HWiNFO sensors of a profile from another computer. A
//! file of its own: `import.rs`, the nearest, extracts archives and needs no sensors.
// Clippy only exempts `#[test]` bodies, not the helpers of a test crate.
#![allow(clippy::unwrap_used)]

use ip_model::{
    BarItem, DisplayItem, GaugeItem, GroupItem, HttpImageItem, SensorBinding, SensorImageItem,
    SensorItem, SensorType,
};
use ip_store::{HwInfoKey, HwInfoSensors, rebind_hwinfo};

const HERE: HwInfoKey = HwInfoKey {
    id: 7,
    instance: 1,
    entry_id: 3,
};

/// One reading, `CPU` of this computer.
struct Sensors;

impl HwInfoSensors for Sensors {
    fn contains(&self, remote_index: i32, key: HwInfoKey) -> bool {
        remote_index == -1 && key == HERE
    }

    fn find(&self, remote_index: i32, name: &str) -> Option<HwInfoKey> {
        (remote_index == -1 && name == "CPU").then_some(HERE)
    }
}

/// A reading saved on another computer.
fn elsewhere(name: &str) -> SensorBinding {
    SensorBinding {
        sensor_name: name.to_owned(),
        id: 100,
        instance: 0,
        entry_id: 5,
        ..SensorBinding::default()
    }
}

fn sensor(binding: SensorBinding) -> DisplayItem {
    DisplayItem::Sensor(SensorItem {
        binding,
        ..SensorItem::default()
    })
}

fn binding(item: &DisplayItem) -> &SensorBinding {
    match item {
        DisplayItem::Sensor(it) => &it.binding,
        DisplayItem::Bar(it) => &it.binding,
        DisplayItem::Gauge(it) => &it.binding,
        DisplayItem::SensorImage(it) => &it.binding,
        DisplayItem::HttpImage(it) => &it.binding,
        DisplayItem::Group(it) => binding(&it.items[0]),
        other => unreachable!("no sensor in {other:?}"),
    }
}

/// Deduced from the code (`SharedModel.cs:1131-1203`); the groups are a deviation, as
/// `analisi/02` §6.4 asks: the C# program looks at the top level only.
#[test]
fn the_reading_of_the_same_name_is_taken_groups_included() {
    let moved = || elsewhere("CPU");
    let group = GroupItem {
        items: vec![sensor(moved())],
        ..GroupItem::default()
    };
    let mut items = vec![
        sensor(moved()),
        DisplayItem::Bar(BarItem {
            binding: moved(),
            ..BarItem::default()
        }),
        DisplayItem::Gauge(GaugeItem {
            binding: moved(),
            ..GaugeItem::default()
        }),
        DisplayItem::SensorImage(SensorImageItem {
            binding: moved(),
            ..SensorImageItem::default()
        }),
        DisplayItem::HttpImage(HttpImageItem {
            binding: moved(),
            ..HttpImageItem::default()
        }),
        DisplayItem::Group(group),
    ];

    assert_eq!(rebind_hwinfo(&mut items, &Sensors), 6);

    for item in &items {
        let found = binding(item);
        let key = (found.id, found.instance, found.entry_id);
        assert_eq!(key, (7, 1, 3), "{item:?}");
    }
}

#[test]
fn what_is_found_unknown_or_of_another_source_stays() {
    let mut present = elsewhere("Renamed by the user");
    (present.id, present.instance, present.entry_id) = (7, 1, 3);
    let mut remote = elsewhere("CPU");
    remote.hw_info_remote_index = 0;
    let mut libre = elsewhere("CPU");
    libre.sensor_type = SensorType::Libre;
    // Names are compared exactly.
    let bindings = [present, remote, libre, elsewhere("cpu")];
    let mut items: Vec<_> = bindings.into_iter().map(sensor).collect();
    let before = items.clone();
    assert_eq!(rebind_hwinfo(&mut items, &Sensors), 0);
    assert_eq!(items, before);
}
