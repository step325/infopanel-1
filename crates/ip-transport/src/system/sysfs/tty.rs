//! Serial ports of USB devices (`/sys/class/tty`).

use std::path::PathBuf;

use super::usb::UsbDevice;
use super::{driver_of, name_of};
use crate::system::usb_instance_id;
use crate::{DeviceInfo, TransportKind};

pub(super) fn entry(class: PathBuf) -> Option<DeviceInfo> {
    let (device, interface) = UsbDevice::above(&class.join("device"))?;
    let id = usb_instance_id(device.usb_id, device.instance());
    let path = format!("/dev/{}", name_of(&class)?);
    let mut info = device.entry(TransportKind::Serial, &id, &path);
    info.driver = interface.and_then(|interface| driver_of(&interface));
    Some(info)
}
