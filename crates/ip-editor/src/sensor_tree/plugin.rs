//! The tree of the plugins: plugin, container, entry (`PluginSensors.xaml.cs`).

use super::{TreeContent, TreeKey, TreeNode, child, icons};
use crate::sensor::{SensorKey, SensorPick};

/// An entry of a plugin, as the program passes it to the editor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginRow {
    /// Identifier of the plugin.
    pub plugin_id: String,
    /// Name of the plugin.
    pub plugin_name: String,
    /// Identifier of the container inside the plugin.
    pub container_id: String,
    /// Name of the container.
    pub container_name: String,
    /// The `/plugin/container/entry` path the profiles save.
    pub id: String,
    /// Name of the entry.
    pub name: String,
    /// Unit of its value.
    pub unit: String,
    /// The value is a table.
    pub is_table: bool,
    /// The columns the plugin suggests for that table.
    pub table_format: Option<String>,
}

fn add(roots: &mut Vec<TreeNode>, row: &PluginRow) {
    let branch = |key, name: &str| TreeNode::new(key, name, icons::NONE, TreeContent::Branch);
    let key = TreeKey::Plugin(row.plugin_id.clone());
    let plugin = child(roots, branch(key, &row.plugin_name));
    let key = TreeKey::Section(row.container_id.clone());
    let container = child(&mut plugin.children, branch(key, &row.container_name));
    let pick = SensorPick {
        name: row.name.clone(),
        unit: row.unit.clone(),
        key: SensorKey::Plugin(row.id.clone()),
        table_format: row.table_format.clone(),
    };
    child(&mut container.children, TreeNode::leaf(pick, row.is_table));
}

/// The tree of the entries, in the order the plugins give them.
pub fn plugin_tree(rows: &[PluginRow]) -> Vec<TreeNode> {
    let mut roots = Vec::new();
    rows.iter().for_each(|row| add(&mut roots, row));
    roots
}
