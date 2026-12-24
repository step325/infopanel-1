//! The tree of LibreHardwareMonitor: hardware, quantity, sensor
//! (`LibreSensors.xaml.cs`).

use ip_sensors::libre::{Catalog, LibreSensor, unit_for};

use super::{TreeContent, TreeKey, TreeNode, child, icons};
use crate::sensor::{SensorKey, SensorPick};

/// A sensor of a part of some hardware goes under the whole.
fn add(roots: &mut Vec<TreeNode>, catalog: &Catalog, sensor: &LibreSensor) {
    let Some(own) = catalog.hardware.get(sensor.hardware) else {
        return;
    };
    let whole = own.parent.and_then(|at| catalog.hardware.get(at));
    let top = whole.unwrap_or(own);
    let key = TreeKey::Hardware(top.id.to_string());
    let icon = icons::libre_hardware(&top.kind);
    let hardware = TreeNode::new(key, &top.name, icon, TreeContent::Hardware);
    let hardware = child(roots, hardware);
    let key = TreeKey::Section(sensor.kind.to_string());
    let icon = icons::libre_section(&sensor.kind);
    let section = TreeNode::new(key, &sensor.kind, &icon, TreeContent::Branch);
    let section = child(&mut hardware.children, section);
    let pick = SensorPick {
        name: sensor.name.to_string(),
        unit: unit_for(&sensor.kind).to_owned(),
        key: SensorKey::Libre(sensor.id.to_string()),
        table_format: None,
    };
    child(&mut section.children, TreeNode::leaf(pick, false));
}

/// The tree of everything found, in the order of the catalog.
pub fn libre_tree(catalog: &Catalog) -> Vec<TreeNode> {
    let mut roots = Vec::new();
    let sensors = catalog.sensors.iter();
    sensors.for_each(|sensor| add(&mut roots, catalog, sensor));
    roots
}
