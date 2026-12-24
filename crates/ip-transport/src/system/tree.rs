//! The nodes of the device tree of the system and the USB device above one.

use super::ids::is_usb_device;

/// How far up a device is looked for; a tree is far shallower.
const DEPTH: usize = 8;

/// What the system says of one node.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeviceNode {
    /// Instance identifier.
    pub instance_id: String,
    /// Instance identifier of the parent.
    pub parent: Option<String>,
    /// `LocationInformation`.
    pub location: Option<String>,
    /// First of the location paths.
    pub location_path: Option<String>,
    /// Service (driver) of the node.
    pub service: Option<String>,
}

impl DeviceNode {
    /// `LocationInformation`, which the C# saves; the location path for a
    /// device that has none.
    pub(crate) fn place(&self) -> Option<String> {
        let known = |text: &&String| !text.is_empty();
        let said = self.location.as_ref().filter(known);
        said.or_else(|| self.location_path.as_ref().filter(known))
            .cloned()
    }
}

/// The device tree of the system.
pub trait DeviceTree {
    /// The node of this instance identifier.
    fn node(&self, instance_id: &str) -> Option<DeviceNode>;

    /// The instance identifiers of the nodes right below.
    fn children(&self, instance_id: &str) -> Vec<String>;
}

/// The node of the whole USB device that `instance_id` is, or belongs to.
pub(crate) fn usb_device(tree: &dyn DeviceTree, instance_id: &str) -> Option<DeviceNode> {
    let mut node = tree.node(instance_id)?;
    for _ in 0..DEPTH {
        if is_usb_device(&node.instance_id) {
            return Some(node);
        }
        node = tree.node(node.parent.as_deref()?)?;
    }
    None
}
