//! A tree of plugin sensors, and reading a tree in the tests.
#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

use ip_editor::{PluginRow, TreeNode, plugin_tree};

pub fn plugin(id: &str, name: &str, table: Option<&str>) -> PluginRow {
    PluginRow {
        plugin_id: "system".to_owned(),
        plugin_name: "System Info".to_owned(),
        container_id: "disk".to_owned(),
        container_name: "Drives".to_owned(),
        id: id.to_owned(),
        name: name.to_owned(),
        unit: "GB".to_owned(),
        is_table: table.is_some(),
        table_format: table.map(str::to_owned),
    }
}

pub fn names(nodes: &[TreeNode]) -> String {
    let word = |node: &TreeNode| {
        let inside = names(&node.children);
        let name = node.name.replace(' ', "_");
        if inside.is_empty() {
            name
        } else {
            format!("{name}[{inside}]")
        }
    };
    nodes.iter().map(word).collect::<Vec<_>>().join(" ")
}

pub fn leaf<'a>(nodes: &'a [TreeNode], name: &str) -> &'a TreeNode {
    fn find<'a>(nodes: &'a [TreeNode], name: &str) -> Option<&'a TreeNode> {
        nodes.iter().find_map(|node| {
            let here = (node.name == name).then_some(node);
            here.or_else(|| find(&node.children, name))
        })
    }
    find(nodes, name).unwrap()
}

pub fn tree() -> Vec<TreeNode> {
    plugin_tree(&[
        plugin("/system/disk/free", "Free Space", None),
        plugin("/system/disk/used", "Used Space", None),
        plugin("/system/disk/list", "All Drives", Some("0:200|1:60")),
    ])
}
