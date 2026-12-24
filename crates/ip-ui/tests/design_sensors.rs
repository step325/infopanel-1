//! The trees of the three sources.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::Modifiers;
use ip_model::{DisplayItem, SensorType};
use ip_sensors::hwinfo::Connection;
use ip_sensors::libre::{Catalog, LibreHardware, LibreSensor};
use ip_sensors::{BlockKey, HwInfoKey, Numbers, Reading, SensorId, SensorStore, Value};
use ip_ui::{AppState, HwInfoRow, Page, PluginRow};

fn reading(unit: &str, now: f64) -> Reading {
    let numbers = Numbers {
        now,
        min: now,
        max: now,
        average: None,
    };
    Reading {
        name: "x".into(),
        kind: "Temperature".into(),
        unit: unit.into(),
        value: Value::Number(numbers),
    }
}

fn row_of(remote: i32, name: &str) -> HwInfoRow {
    HwInfoRow {
        remote,
        id: 0xf000_0300,
        instance: 1,
        entry: 7,
        group: "CPU [#0]".into(),
        name: name.into(),
        kind: "Temperature".into(),
        unit: "°C".into(),
    }
}

fn with_hwinfo(mut state: AppState) -> AppState {
    let store = SensorStore::new();
    let key = HwInfoKey {
        remote: HwInfoKey::LOCAL,
        id: 0xf000_0300,
        instance: 1,
        entry: 7,
    };
    let entries = vec![(SensorId::HwInfo(key), reading("°C", 41.5))];
    store.publish(BlockKey::HwInfo(HwInfoKey::LOCAL), entries);
    state.sensors.readings = store.snapshot();
    state.sensors.connections = [(-1, "Local"), (1, "Remote 1: DESK")]
        .map(|(remote, name)| Connection {
            remote,
            name: name.into(),
        })
        .into();
    state.sensors.hwinfo = vec![row_of(-1, "Package"), row_of(1, "Far Package")];
    state
}

fn open(ui: &mut Ui, path: &[&str]) {
    for name in path {
        click(ui, name);
    }
}

fn over_hwinfo(dir: &TempDir) -> Ui {
    design_on(with_hwinfo(design_state(dir, Vec::new())))
}

#[test]
fn without_hwinfo_the_page_explains_what_to_do() {
    let dir = TempDir::new();
    let ui = design(&dir, Vec::new());
    assert!(says(&ui, "unable to communicate with HWiNFO"));
}

#[test]
fn an_hwinfo_reading_shows_its_value_and_becomes_an_item() {
    let dir = TempDir::new();
    let mut ui = over_hwinfo(&dir);
    open(&mut ui, &["CPU [#0]", "Temperature", "Package"]);
    assert!(shows(&ui, "41.5 °C"), "as ToFormattedString writes it");
    assert!(says(&ui, "0xf0000300") && says(&ui, "0x7"));
    click(&mut ui, "As Text");
    let DisplayItem::Sensor(item) = first_item(&ui) else {
        panic!("not a sensor");
    };
    assert_eq!((item.unit.as_str(), item.binding.entry_id), ("°C", 7));
    assert_eq!(item.binding.sensor_type, SensorType::HwInfo);
    assert!(!shows(&ui, "As Table"), "only plugins publish tables");
}

#[test]
fn the_other_connections_have_their_own_tree() {
    let dir = TempDir::new();
    let mut ui = over_hwinfo(&dir);
    choose(&mut ui, "Connection", "Remote 1: DESK");
    open(&mut ui, &["CPU [#0]", "Temperature"]);
    assert!(shows(&ui, "Far Package") && !shows(&ui, "Package"));
}

#[test]
fn searching_opens_what_matches() {
    let dir = TempDir::new();
    let mut ui = over_hwinfo(&dir);
    write(&mut ui, "Search Sensors", "pack");
    assert!(shows(&ui, "Package"));
}

fn catalog() -> Catalog {
    let hardware = LibreHardware {
        id: "/cpu/0".into(),
        name: "Ryzen".into(),
        kind: "Cpu".into(),
        parent: None,
    };
    let sensor = LibreSensor {
        id: "/cpu/0/load/0".into(),
        name: "Total".into(),
        kind: "Load".into(),
        hardware: 0,
        index: 0,
    };
    Catalog {
        generation: 1,
        hardware: vec![hardware],
        sensors: vec![sensor],
    }
}

#[test]
fn the_libre_tree_adds_names_and_sensors() {
    let dir = TempDir::new();
    let mut state = design_state(&dir, Vec::new());
    state.sensors.libre = catalog();
    let mut ui = design_on(state);
    click(&mut ui, "Libre");
    click(&mut ui, "Ryzen");
    click(&mut ui, "Add Name");
    assert_eq!(selected(&ui), ["Ryzen"]);
    open(&mut ui, &["Load", "Total"]);
    click(&mut ui, "As Bar");
    let DisplayItem::Bar(bar) = session(&ui).items()[1].clone() else {
        panic!("{}", tree(&ui));
    };
    assert_eq!(bar.binding.libre_sensor_id, "/cpu/0/load/0");
}

#[test]
fn a_disabled_libre_says_so_and_leads_to_the_settings() {
    let dir = TempDir::new();
    let mut state = design_state(&dir, Vec::new());
    state.settings.sensors.libre_hardware_monitor = false;
    let mut ui = design_on(state);
    click(&mut ui, "Libre");
    assert!(says(&ui, "disabled in settings"));
    click(&mut ui, "Open Settings");
    assert_eq!(ui.state().state().page(), Page::Settings);
}

fn table_entry() -> PluginRow {
    PluginRow {
        plugin_id: "p".into(),
        plugin_name: "Processes".into(),
        container_id: "c".into(),
        container_name: "Busiest".into(),
        id: "/p/c/e".into(),
        name: "List".into(),
        unit: String::new(),
        is_table: true,
        table_format: Some("0:20".into()),
    }
}

#[test]
fn a_table_of_a_plugin_becomes_a_table_and_replaces_a_sensor() {
    let dir = TempDir::new();
    let mut state = design_state(&dir, vec![text_at("a", 0, 0)]);
    state.sensors.plugins = vec![table_entry()];
    let mut ui = design_on(state);
    // The side menu has an entry of the same name.
    click_last(&mut ui, "Plugins");
    open(&mut ui, &["Processes", "Busiest", "List"]);
    assert!(shows(&ui, "As Web Image"));
    click(&mut ui, "As Table");
    let DisplayItem::TableSensor(table) = session(&ui).items()[1].clone() else {
        panic!("{}", tree(&ui));
    };
    assert_eq!(table.table_format, "0:20");
    click_row(&mut ui, "a", Modifiers::NONE);
    click(&mut ui, "Replace");
    assert_eq!(tree(&ui), "a List", "a text shows no sensor");
}
