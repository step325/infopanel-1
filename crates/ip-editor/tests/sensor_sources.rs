//! What the sources of sensors give to their trees: hardware of LibreHardwareMonitor,
//! rows of the shared memory of HWiNFO, identifiers and connections.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::trees::{leaf, names};
use ip_editor::{
    HwInfoRow, NewItem, SensorKey, SensorShape, TreeContent, choose_connection, hwinfo_rows,
    hwinfo_tree, libre_tree,
};
use ip_sensors::hwinfo::{Header, HwInfoKind, Layout, ReadingBlock, SensorBlock};
use ip_sensors::libre::{Catalog, LibreHardware, LibreSensor};

#[test]
fn a_piece_of_hardware_becomes_a_fixed_text_and_no_sensor() {
    let catalog = Catalog {
        generation: 1,
        hardware: vec![LibreHardware {
            id: "/gpu/0".into(),
            name: "RTX".into(),
            kind: "GpuNvidia".into(),
            parent: None,
        }],
        sensors: vec![
            LibreSensor {
                id: "/gpu/0/temperature/0".into(),
                name: "Core".into(),
                kind: "Temperature".into(),
                hardware: 0,
                index: 0,
            },
            // A sensor of hardware that is not there is left out.
            LibreSensor {
                id: "/lost".into(),
                name: "Lost".into(),
                kind: "Load".into(),
                hardware: 9,
                index: 0,
            },
        ],
    };
    let tree = libre_tree(&catalog);
    assert_eq!(names(&tree), "RTX[Temperature[Core]]");
    let hardware = leaf(&tree, "RTX");
    assert_eq!(
        hardware.hardware_text(),
        Some(NewItem::HardwareName("RTX".to_owned()))
    );
    assert!(hardware.shapes().is_empty());
    let TreeContent::Sensor(core) = &leaf(&tree, "Core").content else {
        panic!("a sensor");
    };
    assert_eq!(core.pick.unit, "°C");
    let six = [
        SensorShape::Value,
        SensorShape::Graph,
        SensorShape::Bar,
        SensorShape::Donut,
        SensorShape::Gauge,
        SensorShape::Image,
    ];
    assert_eq!(leaf(&tree, "Core").shapes(), six);
}

#[test]
fn the_identifiers_under_the_tree_are_written_as_the_original_does() {
    let key = SensorKey::HwInfo {
        remote: -1,
        id: 0xF000_0100,
        instance: 0,
        entry: 16_777_216,
    };
    let expected = [
        ("Id", "0xf0000100".to_owned()),
        ("Instance", "0x0".to_owned()),
        ("Entry Id", "0x1000000".to_owned()),
    ];
    assert_eq!(key.identifiers(), expected);
    let libre = SensorKey::Libre("/cpu/0".to_owned());
    assert_eq!(libre.identifiers(), [("Sensor Id", "/cpu/0".to_owned())]);
}

#[test]
fn the_connection_stays_or_falls_back_to_the_local_one() {
    assert_eq!(choose_connection(Some(2), &[-1, 1, 2]), Some(2));
    assert_eq!(choose_connection(Some(3), &[1, -1]), Some(-1));
    assert_eq!(choose_connection(None, &[1, 2]), Some(1));
    assert_eq!(choose_connection(Some(1), &[]), None);
}

#[test]
fn the_rows_of_the_shared_memory_carry_the_name_of_their_group() {
    let group = SensorBlock {
        id: 7,
        instance: 1,
        name_default: "CPU".into(),
        name_custom: "My CPU".into(),
    };
    let reading = |sensor_index, id| ReadingBlock {
        kind: HwInfoKind::Temperature,
        sensor_index,
        id,
        name_default: "Core".into(),
        name_custom: "Mine".into(),
        unit: "°C".into(),
        value: 1.0,
        min: 0.0,
        max: 2.0,
        average: 1.0,
    };
    let mut header = [0_u8; Header::SIZE];
    header[..4].copy_from_slice(b"SiWH");
    let layout = Layout {
        header: Header::parse(&header).unwrap(),
        sensors: vec![group],
        readings: vec![reading(0, 5), reading(4, 6)],
    };
    let rows = hwinfo_rows(&layout, -1);
    let expected = HwInfoRow {
        remote: -1,
        id: 7,
        instance: 1,
        entry: 5,
        group: "CPU".to_owned(),
        name: "Core".to_owned(),
        kind: "Temperature".to_owned(),
        unit: "°C".to_owned(),
    };
    assert_eq!(rows, [expected]);
    assert_eq!(names(&hwinfo_tree(&rows, -1)), "CPU[Temperature[Core]]");
}
