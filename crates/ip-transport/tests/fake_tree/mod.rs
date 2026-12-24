//! The fake list of the nodes of the system.

use std::collections::BTreeMap;

use ip_transport::system::{DeviceNode, DeviceTree};

#[derive(Default)]
pub struct Tree(BTreeMap<String, DeviceNode>);

impl Tree {
    pub fn add(&mut self, id: &str, parent: Option<&str>) -> &mut DeviceNode {
        let node = self.0.entry(id.to_owned()).or_default();
        node.instance_id = id.to_owned();
        node.parent = parent.map(str::to_owned);
        node
    }
}

impl DeviceTree for Tree {
    fn node(&self, instance_id: &str) -> Option<DeviceNode> {
        self.0.get(instance_id).cloned()
    }

    fn children(&self, instance_id: &str) -> Vec<String> {
        let of = |node: &&DeviceNode| node.parent.as_deref() == Some(instance_id);
        let found = self.0.values().filter(of);
        found.map(|node| node.instance_id.clone()).collect()
    }
}

/// One composite MS9132: the device, its video interface and its HID interface
/// with two collections; each node below the device says a place of its own.
fn bridge(tree: &mut Tree, device: &str, place: &str, n: &str) {
    let hub = r"USB\ROOT_HUB30\4&0";
    tree.add(device, Some(hub)).location = Some(place.to_owned());
    tree.add(device, Some(hub)).service = Some("usbccgp".into());
    let video = format!(r"USB\VID_345F&PID_9132&MI_03\7&{n}&0&0003");
    let node = tree.add(&video, Some(device));
    node.location = Some("0000.0014.0000.003".into());
    node.service = Some("WinUSB".into());
    let hid = format!(r"USB\VID_345F&PID_9132&MI_00\7&{n}&0&0000");
    tree.add(&hid, Some(device)).location = Some("0000.0014.0000.000".into());
    let child = if n == "AB" { "CD" } else { "EF" };
    for (collection, last) in [("COL01", "0000"), ("COL02", "0001")] {
        let id = format!(r"HID\VID_345F&PID_9132&MI_00&{collection}\8&{child}&0&{last}");
        tree.add(&id, Some(&hid)).location = Some(collection.to_owned());
    }
}

pub fn two_bridges() -> Tree {
    let mut tree = Tree::default();
    let first = r"USB\VID_345F&PID_9132\6&1A2B&0&2";
    bridge(&mut tree, first, "Port_#0002.Hub_#0004", "AB");
    let second = r"USB\VID_345F&PID_9132\6&1A2B&0&3";
    bridge(&mut tree, second, "Port_#0003.Hub_#0004", "GH");
    tree
}
