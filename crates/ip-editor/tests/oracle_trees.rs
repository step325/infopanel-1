//! The three sensor trees against those the Windows program builds from the same made up
//! sensors (`tools/oracle/editor-trees`): every value here is observed.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use ip_editor::{
    HwInfoRow, PluginRow, SensorKey, TreeContent, TreeNode, hwinfo_tree, libre_tree, plugin_tree,
};
use ip_sensors::libre::{Catalog, LibreHardware, LibreSensor};

const SENSORS: &str = include_str!("data/oracle/sensors.tsv");
const TREES: &str = include_str!("data/oracle/trees.tsv");

fn rows(source: &str) -> impl Iterator<Item = Vec<&str>> {
    let split = SENSORS
        .lines()
        .map(|line| line.split('\t').collect::<Vec<_>>());
    let source = source.to_owned();
    split.filter(move |row| row[0] == source)
}

fn details(node: &TreeNode) -> String {
    let TreeContent::Sensor(leaf) = &node.content else {
        return String::new();
    };
    match &leaf.pick.key {
        SensorKey::HwInfo {
            remote,
            id,
            instance,
            entry,
        } => format!("{remote},{id},{instance},{entry}"),
        SensorKey::Libre(id) | SensorKey::Plugin(id) => id.clone(),
    }
}

fn dump(tree: &str, nodes: &[TreeNode], depth: usize, out: &mut Vec<String>) {
    for node in nodes {
        let (name, icon) = (&node.name, &node.icon);
        out.push(format!(
            "{tree}\t{depth}\t{name}\t{icon}\t{}",
            details(node)
        ));
        dump(tree, &node.children, depth + 1, out);
    }
}

fn expected(tree: &str) -> Vec<&'static str> {
    let prefix = format!("{tree}\t");
    TREES
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .collect()
}

fn hwinfo_rows() -> Vec<HwInfoRow> {
    let row = |row: Vec<&str>| HwInfoRow {
        remote: row[1].parse().unwrap(),
        id: row[2].parse().unwrap(),
        instance: row[3].parse().unwrap(),
        entry: row[5].parse().unwrap(),
        kind: row[6].to_owned(),
        group: row[7].to_owned(),
        name: row[8].to_owned(),
        unit: "°C".to_owned(),
    };
    rows("hwinfo").map(row).collect()
}

#[test]
fn the_hwinfo_tree_of_each_connection_is_that_of_the_original() {
    let all = hwinfo_rows();
    for (remote, tree) in [(-1, "hwinfo-1"), (1, "hwinfo1")] {
        let mut out = Vec::new();
        dump(tree, &hwinfo_tree(&all, remote), 0, &mut out);
        assert!(!out.is_empty());
        assert_eq!(out, expected(tree));
    }
}

#[test]
fn the_libre_tree_is_that_of_the_original() {
    let hardware = rows("hardware").map(|row| LibreHardware {
        id: Arc::from(row[2]),
        kind: Arc::from(row[3]),
        parent: row[4].parse().ok(),
        name: Arc::from(row[5]),
    });
    let sensors = rows("libre").map(|row| LibreSensor {
        id: Arc::from(row[1]),
        hardware: row[2].parse().unwrap(),
        kind: Arc::from(row[3]),
        name: Arc::from(row[4]),
        index: 0,
    });
    let catalog = Catalog {
        generation: 1,
        hardware: hardware.collect(),
        sensors: sensors.collect(),
    };
    let mut out = Vec::new();
    dump("libre", &libre_tree(&catalog), 0, &mut out);
    assert_eq!(out, expected("libre"));
}

#[test]
fn the_plugin_tree_is_that_of_the_original() {
    let row = |row: Vec<&str>| PluginRow {
        plugin_id: row[1].to_owned(),
        plugin_name: row[2].to_owned(),
        container_id: row[3].to_owned(),
        container_name: row[4].to_owned(),
        id: row[5].to_owned(),
        name: row[6].to_owned(),
        ..PluginRow::default()
    };
    let readings: Vec<PluginRow> = rows("plugin").map(row).collect();
    let mut out = Vec::new();
    dump("plugin", &plugin_tree(&readings), 0, &mut out);
    assert_eq!(out, expected("plugin"));
}
