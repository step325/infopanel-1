//! A USB device of sysfs and the entry of one of its interfaces.

use std::path::{Path, PathBuf};

use super::{attribute, entries, name_of};
use crate::system::usb_instance_id;
use crate::{DeviceInfo, TransportKind, UsbId};

pub(super) struct UsbDevice {
    directory: PathBuf,
    /// The bus and the ports it hangs from (`1-2.3`): its physical place.
    pub name: String,
    pub usb_id: UsbId,
    serial: Option<String>,
}

fn hexadecimal(directory: &Path, name: &str) -> Option<u16> {
    u16::from_str_radix(&attribute(directory, name)?, 16).ok()
}

impl UsbDevice {
    pub fn at(directory: &Path) -> Option<Self> {
        let vendor = hexadecimal(directory, "idVendor")?;
        let product = hexadecimal(directory, "idProduct")?;
        Some(Self {
            directory: directory.to_path_buf(),
            name: name_of(directory)?,
            usb_id: UsbId::new(vendor, product),
            serial: attribute(directory, "serial"),
        })
    }

    /// The device a node hangs below, with the interface between the two.
    pub fn above(node: &Path) -> Option<(Self, Option<PathBuf>)> {
        let node = node.canonicalize().ok()?;
        let device = node.ancestors().find_map(Self::at)?;
        let mut nodes = node.ancestors();
        let interface = nodes.find(|a| attribute(a, "bInterfaceNumber").is_some());
        Some((device, interface.map(Path::to_path_buf)))
    }

    /// The directories of its interfaces.
    pub fn interfaces(&self) -> Vec<PathBuf> {
        let prefix = format!("{}:", self.name);
        let mut found = entries(&self.directory);
        found.retain(|path| name_of(path).is_some_and(|name| name.starts_with(&prefix)));
        found
    }

    /// The serial number, or the place for a device without one.
    pub fn instance(&self) -> &str {
        self.serial.as_deref().unwrap_or(&self.name)
    }

    /// The entry of an interface of this device.
    pub fn entry(&self, kind: TransportKind, instance_id: &str, path: &str) -> DeviceInfo {
        let mut info = DeviceInfo::new(kind, instance_id, path);
        info.usb_id = Some(self.usb_id);
        info.parent_id = Some(usb_instance_id(self.usb_id, self.instance()));
        info.location = Some(self.name.clone());
        info.serial_number = self.serial.clone();
        info.manufacturer = attribute(&self.directory, "manufacturer");
        info.product = attribute(&self.directory, "product");
        info
    }
}
