//! One entry of the list, from the identifier of its node.

use super::ids::usb_id_of;
use super::tree::{DeviceTree, usb_device};
use crate::{DeviceInfo, TransportKind};

/// Drivers that give a program the endpoints of a USB device, the only ones
/// LibUsbDotNet lists on Windows.
const RAW_USB: [&str; 3] = ["WinUSB", "libusb0", "libusbK"];
/// The driver of a device of several interfaces, each with its own below.
const COMPOSITE: &str = "usbccgp";

/// The entry of the interface at `instance_id`, opened through `path`. Its
/// position is that of the whole device, never that of the interface, and its
/// parent identifier that of the device.
#[must_use]
pub fn entry(
    tree: &dyn DeviceTree,
    kind: TransportKind,
    instance_id: &str,
    path: &str,
) -> DeviceInfo {
    let node = tree.node(instance_id);
    let device = usb_device(tree, instance_id);
    let mut info = DeviceInfo::new(kind, instance_id, path);
    info.parent_id = device.as_ref().map(|device| device.instance_id.clone());
    if kind != TransportKind::Scsi {
        let of_parent = || info.parent_id.as_deref().and_then(usb_id_of);
        info.usb_id = usb_id_of(instance_id).or_else(of_parent);
    }
    info.location = device.as_ref().or(node.as_ref()).and_then(|n| n.place());
    info.driver = node.and_then(|node| node.service);
    info
}

/// The raw USB driver of the device, or of one of its interfaces; none for a
/// device that no program reaches over bulk.
#[must_use]
pub fn raw_usb_driver(tree: &dyn DeviceTree, instance_id: &str) -> Option<String> {
    let raw = |service: &String| RAW_USB.iter().any(|r| r.eq_ignore_ascii_case(service));
    let own = tree.node(instance_id)?.service?;
    if !own.eq_ignore_ascii_case(COMPOSITE) {
        return Some(own).filter(raw);
    }
    let mut below = tree.children(instance_id).into_iter();
    below.find_map(|child| tree.node(&child)?.service.filter(raw))
}
