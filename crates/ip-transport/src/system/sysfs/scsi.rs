//! SCSI disks (`/sys/class/scsi_generic`), the USB ones with their device.

use std::path::PathBuf;

use super::usb::UsbDevice;
use super::{attribute, driver_of, name_of};
use crate::system::scsi_instance_id;
use crate::{DeviceInfo, TransportKind};

pub(super) fn entry(class: PathBuf) -> Option<DeviceInfo> {
    let disk = class.join("device");
    let vendor = attribute(&disk, "vendor")?;
    let product = attribute(&disk, "model").unwrap_or_default();
    let id = scsi_instance_id(&vendor, &product);
    let path = format!("/dev/{}", name_of(&class)?);
    let mut info = match UsbDevice::above(&disk) {
        Some((device, interface)) => {
            let mut info = device.entry(TransportKind::Scsi, &id, &path);
            info.driver = interface.and_then(|interface| driver_of(&interface));
            info
        }
        None => DeviceInfo::new(TransportKind::Scsi, &id, &path),
    };
    // The list says no VID and PID of a disk.
    info.usb_id = None;
    info.manufacturer = Some(vendor);
    info.product = Some(product);
    Some(info)
}
