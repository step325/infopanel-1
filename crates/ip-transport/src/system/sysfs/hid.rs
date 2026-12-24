//! HID interfaces of USB devices (`/sys/class/hidraw`).

use std::fs;
use std::path::PathBuf;

use super::usb::UsbDevice;
use super::{attribute, driver_of, name_of};
use crate::wire::report_layout;
use crate::{DeviceInfo, TransportKind};

pub(super) fn entry(class: PathBuf) -> Option<DeviceInfo> {
    let node = class.join("device");
    let (device, interface) = UsbDevice::above(&node)?;
    let interface = interface?;
    let number = attribute(&interface, "bInterfaceNumber")?;
    let (vendor, product) = (device.usb_id.vendor, device.usb_id.product);
    let instance = device.instance();
    let id = format!(r"HID\VID_{vendor:04X}&PID_{product:04X}&MI_{number}\{instance}");
    let path = format!("/dev/{}", name_of(&class)?);
    let mut info = device.entry(TransportKind::Hid, &id, &path);
    info.driver = driver_of(&interface);
    let descriptor = fs::read(node.join("report_descriptor")).ok();
    info.report_lengths = descriptor.map(|bytes| report_layout(&bytes).lengths);
    Some(info)
}
