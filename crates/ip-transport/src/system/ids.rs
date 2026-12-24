//! The identifiers, in the form of Windows, that the C# saves in its settings.

use crate::UsbId;

/// The four hexadecimal digits at the start of `text`.
fn hex4(text: &str) -> Option<u16> {
    let digits = text.get(..4)?;
    let hexadecimal = digits.bytes().all(|b| b.is_ascii_hexdigit());
    u16::from_str_radix(digits, 16).ok().filter(|_| hexadecimal)
}

/// VID and PID as an instance identifier says them
/// (`VID_([0-9A-F]{4})&PID_([0-9A-F]{4})`, `TuringPanelHelper.cs:181`).
#[must_use]
pub fn usb_id_of(instance_id: &str) -> Option<UsbId> {
    let upper = instance_id.to_ascii_uppercase();
    let after = &upper[upper.find("VID_")? + 4..];
    let vendor = hex4(after)?;
    let product = hex4(after.get(4..)?.strip_prefix("&PID_")?)?;
    Some(UsbId::new(vendor, product))
}

/// Whether the identifier is that of a whole USB device, not of one of its
/// interfaces or of a node below it.
pub(crate) fn is_usb_device(instance_id: &str) -> bool {
    let upper = instance_id.to_ascii_uppercase();
    let hardware = upper.strip_prefix(r"USB\VID_");
    let first = hardware.and_then(|rest| rest.split('\\').next());
    first.is_some_and(|part| !part.contains("&MI_"))
}

/// The identifier of a USB device (`DeviceID`), `instance` being what tells it
/// from the others of its VID and PID.
#[must_use]
pub fn usb_instance_id(usb_id: UsbId, instance: &str) -> String {
    let (vendor, product) = (usb_id.vendor, usb_id.product);
    format!(r"USB\VID_{vendor:04X}&PID_{product:04X}\{instance}")
}

/// The `DeviceId` the C# builds for a disk from its trimmed strings
/// (`ThermalrightPanelHelper.cs:173`).
#[must_use]
pub fn scsi_instance_id(vendor: &str, product: &str) -> String {
    format!(r"SCSI\{vendor}_{product}")
}

/// The serial number at the end of an instance identifier of Windows; none for
/// an end that Windows made up, which it joins with `&`.
#[must_use]
pub fn serial_of(instance_id: &str) -> Option<String> {
    let (_, last) = instance_id.rsplit_once('\\')?;
    let made_up = last.is_empty() || last.contains('&');
    (!made_up).then(|| last.to_owned())
}
