//! USB devices with an interface a program may claim.

use std::path::PathBuf;

use super::driver_of;
use super::usb::UsbDevice;
use crate::system::usb_instance_id;
use crate::{DeviceInfo, TransportKind};

/// The driver of a claimed interface is that of usbfs itself.
const CLAIMED: &str = "usbfs";

/// A device with an interface free or already claimed by a program; those the
/// kernel drivers hold are left to them.
pub(super) fn entry(directory: PathBuf) -> Option<DeviceInfo> {
    let device = UsbDevice::at(&directory)?;
    let driver = device
        .interfaces()
        .iter()
        .map(|interface| driver_of(interface))
        .find(|driver| driver.as_deref().is_none_or(|name| name == CLAIMED))?;
    let id = usb_instance_id(device.usb_id, device.instance());
    let mut info = device.entry(TransportKind::Bulk, &id, directory.to_str()?);
    info.driver = driver;
    Some(info)
}
