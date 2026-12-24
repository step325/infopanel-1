//! The three trees of sensors of the design page. A tree is built anew from what a source
//! publishes; the interface replaces its own when the two differ, so that sensors that
//! appear, vanish or swap places are always seen, unlike in the original.

mod hwinfo;
mod icons;
mod libre;
mod plugin;
mod search;

use crate::creation::{NewItem, SensorShape};
use crate::sensor::{SensorKey, SensorPick};

pub use hwinfo::{HwInfoRow, choose_connection, hwinfo_rows, hwinfo_tree};
pub use libre::libre_tree;
pub use plugin::{PluginRow, plugin_tree};
pub use search::filter_tree;

/// Names a node among those of its parent, the same from one build to the next: the
/// interface keeps by it what is open and selected.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TreeKey {
    /// A sensor group of HWiNFO.
    HwInfoGroup {
        /// Its identifier.
        id: u32,
        /// Its instance.
        instance: u32,
    },
    /// A piece of hardware of LibreHardwareMonitor.
    Hardware(String),
    /// A plugin.
    Plugin(String),
    /// A quantity, or a container of a plugin.
    Section(String),
    /// A sensor.
    Sensor(SensorKey),
}

/// A leaf of a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorLeaf {
    /// What an item takes from it.
    pub pick: SensorPick,
    /// The plugin publishes a table.
    pub is_table: bool,
}

/// What a node stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeContent {
    /// Only holds other nodes.
    Branch,
    /// Hardware of LibreHardwareMonitor, whose name can be added as a fixed text.
    Hardware,
    /// A sensor.
    Sensor(SensorLeaf),
}

/// One row of a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeNode {
    /// Its identity.
    pub key: TreeKey,
    /// What is written.
    pub name: String,
    /// The name of its image among those of the program; some do not exist, and the
    /// interface then shows none.
    pub icon: String,
    /// What it is.
    pub content: TreeContent,
    /// The nodes under it.
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    fn new(key: TreeKey, name: &str, icon: &str, content: TreeContent) -> Self {
        Self {
            key,
            name: name.to_owned(),
            icon: icon.to_owned(),
            content,
            children: Vec::new(),
        }
    }

    fn leaf(pick: SensorPick, is_table: bool) -> Self {
        let key = TreeKey::Sensor(pick.key.clone());
        let name = pick.name.clone();
        let content = TreeContent::Sensor(SensorLeaf { pick, is_table });
        Self::new(key, &name, icons::NONE, content)
    }

    /// The kinds of item the buttons offer for this node.
    pub fn shapes(&self) -> Vec<SensorShape> {
        use SensorShape::{Bar, Donut, Gauge, Graph, HttpImage, Image, Table, Value};
        let TreeContent::Sensor(leaf) = &self.content else {
            return Vec::new();
        };
        let mut shapes = vec![Value, Graph, Bar, Donut, Gauge, Image];
        if matches!(leaf.pick.key, SensorKey::Plugin(_)) {
            shapes.push(HttpImage);
            shapes.extend(leaf.is_table.then_some(Table));
        }
        shapes
    }

    /// The fixed text with the name of a piece of hardware.
    pub fn hardware_text(&self) -> Option<NewItem> {
        let hardware = self.content == TreeContent::Hardware;
        hardware.then(|| NewItem::HardwareName(self.name.clone()))
    }
}

/// The node of `rows` with this key, added at the end if there is none.
fn child(rows: &mut Vec<TreeNode>, node: TreeNode) -> &mut TreeNode {
    let found = rows.iter().position(|row| row.key == node.key);
    let at = found.unwrap_or_else(|| {
        rows.push(node);
        rows.len() - 1
    });
    &mut rows[at]
}
