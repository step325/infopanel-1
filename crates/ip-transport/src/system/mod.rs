//! The list of the connected devices, apart from how the system is asked: the
//! identifiers, the place of an interface and the sysfs of Linux. All of it is
//! tried with a made list.

mod entry;
mod ids;
mod sysfs;
mod tree;

pub use entry::{entry, raw_usb_driver};
pub use ids::{scsi_instance_id, serial_of, usb_id_of, usb_instance_id};
pub use sysfs::Sysfs;
pub use tree::{DeviceNode, DeviceTree};
