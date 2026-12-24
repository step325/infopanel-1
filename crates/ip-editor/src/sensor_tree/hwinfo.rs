//! The tree of HWiNFO: sensor group, quantity, reading (`HwInfoSensors.xaml.cs`).

use ip_sensors::HwInfoKey;
use ip_sensors::hwinfo::{Layout, ReadingBlock};

use super::{TreeContent, TreeKey, TreeNode, child, icons};
use crate::sensor::{SensorKey, SensorPick};

/// A reading with the name of its group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HwInfoRow {
    /// Connection: -1 for this computer.
    pub remote: i32,
    /// Identifier of the sensor group.
    pub id: u32,
    /// Instance of the sensor group.
    pub instance: u32,
    /// Identifier of the reading.
    pub entry: u32,
    /// Original name of the group.
    pub group: String,
    /// Original name of the reading.
    pub name: String,
    /// Name of the quantity, such as `Temperature`.
    pub kind: String,
    /// Unit.
    pub unit: String,
}

/// The rows of a copy of the shared memory, in the order of HWiNFO. A reading whose
/// group does not exist is left out.
pub fn hwinfo_rows(layout: &Layout, remote: i32) -> Vec<HwInfoRow> {
    let row = |reading: &ReadingBlock| {
        let at = usize::try_from(reading.sensor_index).ok()?;
        let group = layout.sensors.get(at)?;
        Some(HwInfoRow {
            remote,
            id: group.id,
            instance: group.instance,
            entry: reading.id,
            group: group.name_default.to_string(),
            name: reading.name_default.to_string(),
            kind: reading.kind.name().to_owned(),
            unit: reading.unit.to_string(),
        })
    };
    layout.readings.iter().filter_map(row).collect()
}

/// The group of a remote computer begins with its name in brackets, which the list of
/// connections already shows.
fn group_name(row: &HwInfoRow) -> &str {
    let remote = row.remote >= 0 && row.group.starts_with('[');
    let cut = remote.then(|| row.group.split_once("] ")).flatten();
    cut.map_or(row.group.as_str(), |(_, rest)| rest)
}

fn add(roots: &mut Vec<TreeNode>, row: &HwInfoRow) {
    let key = TreeKey::HwInfoGroup {
        id: row.id,
        instance: row.instance,
    };
    let name = group_name(row);
    let icon = icons::hwinfo_hardware(name);
    let group = child(roots, TreeNode::new(key, name, icon, TreeContent::Branch));
    let pick = SensorPick {
        name: row.name.clone(),
        unit: row.unit.clone(),
        key: SensorKey::HwInfo {
            remote: row.remote,
            id: row.id,
            instance: row.instance,
            entry: row.entry,
        },
        table_format: None,
    };
    // Readings of no particular quantity sit right under their group.
    let under = if matches!(row.kind.as_str(), "Other" | "None") {
        group
    } else {
        let key = TreeKey::Section(row.kind.clone());
        let icon = icons::hwinfo_section(&row.kind);
        let section = TreeNode::new(key, &row.kind, icon, TreeContent::Branch);
        child(&mut group.children, section)
    };
    child(&mut under.children, TreeNode::leaf(pick, false));
}

/// The tree of one connection.
pub fn hwinfo_tree(rows: &[HwInfoRow], remote: i32) -> Vec<TreeNode> {
    let mut roots = Vec::new();
    let shown = rows.iter().filter(|row| row.remote == remote);
    shown.for_each(|row| add(&mut roots, row));
    roots
}

/// The connection shown once the list of them changes: the one chosen before, else this
/// computer, else the first.
pub fn choose_connection(previous: Option<i32>, available: &[i32]) -> Option<i32> {
    let listed = |wanted: &i32| available.contains(wanted);
    let local = Some(HwInfoKey::LOCAL);
    previous
        .filter(listed)
        .or_else(|| local.filter(listed))
        .or_else(|| available.first().copied())
}
