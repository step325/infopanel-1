//! New items and replaced sensors, byte for byte as the C# classes are serialised by
//! .NET (`tools/oracle/editor`). Observed, not deduced.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{profile, session};
use ip_editor::{EditSession, NewItem, SensorKey, SensorPick, SensorShape};
use ip_model::{DisplayItem, DisplayItems, FileFormat, write_display_items};

fn pick(name: &str, unit: &str, key: SensorKey) -> SensorPick {
    SensorPick {
        name: name.to_owned(),
        unit: unit.to_owned(),
        key,
        table_format: None,
    }
}

fn hwinfo() -> SensorPick {
    let key = SensorKey::HwInfo {
        remote: 2,
        id: 4_026_531_840,
        instance: 1,
        entry: 16_777_216,
    };
    pick("CPU Package", "°C", key)
}

fn libre() -> SensorPick {
    pick(
        "GPU Core",
        "MHz",
        SensorKey::Libre("/gpu/0/clock/0".to_owned()),
    )
}

fn plugin() -> SensorPick {
    SensorPick {
        table_format: Some("0:50|1:70".to_owned()),
        ..pick(
            "Drives",
            "GB",
            SensorKey::Plugin("/plugin/table".to_owned()),
        )
    }
}

fn plain() -> Vec<NewItem> {
    use NewItem::{Calendar, Clock, Group, Guide, Image, Shape, Text};
    vec![Text, Image, Clock, Calendar, Shape, Group, Guide]
}

fn of(pick: &SensorPick, shapes: &[SensorShape]) -> Vec<NewItem> {
    let item = |shape: &SensorShape| NewItem::Sensor(*shape, pick.clone());
    shapes.iter().map(item).collect()
}

const COMMON: [SensorShape; 6] = [
    SensorShape::Value,
    SensorShape::Graph,
    SensorShape::Bar,
    SensorShape::Donut,
    SensorShape::Gauge,
    SensorShape::Image,
];

fn build(new: &[NewItem]) -> Vec<DisplayItem> {
    let build = |new: &NewItem| new.build(&profile()).unwrap();
    new.iter().map(build).collect()
}

fn xml(items: Vec<DisplayItem>) -> String {
    let list = DisplayItems {
        items,
        format: FileFormat::unix(),
    };
    String::from_utf8(write_display_items(&list)).unwrap()
}

fn plugin_only() -> Vec<NewItem> {
    of(&plugin(), &[SensorShape::HttpImage, SensorShape::Table])
}

#[test]
fn new_items_have_the_values_the_original_gives_them() {
    let mut new = plain();
    new.extend(of(&hwinfo(), &COMMON));
    new.extend(of(&libre(), &COMMON));
    new.push(NewItem::HardwareName("Radeon".to_owned()));
    new.extend(of(&plugin(), &COMMON));
    new.extend(plugin_only());
    let expected = include_str!("data/oracle/created.xml");
    assert_eq!(xml(build(&new)), expected.trim_end_matches('\n'));
}

#[test]
fn a_web_image_and_a_table_need_a_plugin_sensor() {
    for shape in [SensorShape::HttpImage, SensorShape::Table] {
        for sensor in [hwinfo(), libre()] {
            let built = NewItem::Sensor(shape, sensor).build(&profile());
            assert!(built.is_err());
        }
    }
}

/// Selects each item in turn and gives it the sensor.
fn replace_all(editor: &mut EditSession, sensor: &SensorPick) {
    let ids: Vec<_> = editor.nodes().iter().map(|node| node.id()).collect();
    for id in ids {
        editor.select(id);
        editor.replace_sensor(sensor);
    }
}

#[test]
fn replacing_a_sensor_changes_what_the_original_changes() {
    let old = pick("Old", "", SensorKey::Plugin("/plugin/old".to_owned()));
    let mut new = plain();
    new.extend(of(&old, &COMMON));
    new.extend(of(&old, &[SensorShape::HttpImage, SensorShape::Table]));
    let built = build(&new);
    let cases = [
        (hwinfo(), include_str!("data/oracle/replaced_hwinfo.xml")),
        (libre(), include_str!("data/oracle/replaced_libre.xml")),
        (plugin(), include_str!("data/oracle/replaced_plugin.xml")),
    ];
    for (sensor, expected) in cases {
        let mut editor = session("");
        for item in &built {
            editor.clear_selection();
            editor.add_item(item.clone());
        }
        replace_all(&mut editor, &sensor);
        let items = editor.items().to_vec();
        assert_eq!(xml(items), expected.trim_end_matches('\n'));
    }
}
