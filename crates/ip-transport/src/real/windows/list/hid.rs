//! The HID interfaces, one for each collection of a device.

use crate::{DeviceInfo, TransportError};

#[cfg(not(feature = "hid"))]
pub(super) fn list() -> Result<Vec<DeviceInfo>, TransportError> {
    Err(TransportError::Unsupported)
}

#[cfg(feature = "hid")]
fn entry_of(found: &hidapi::DeviceInfo) -> Option<DeviceInfo> {
    use crate::real::windows::cfgmgr::{Tree, instance_of};
    use crate::real::windows::hid_caps::report_lengths;
    use crate::system::entry;
    use crate::{TransportKind, UsbId};

    // Lower case, as HidSharp gives the path the C# saves; Windows opens either.
    let path = found.path().to_str().ok()?.to_ascii_lowercase();
    let id = instance_of(&path)?;
    let mut info = entry(&Tree, TransportKind::Hid, &id, &path);
    info.usb_id = Some(UsbId::new(found.vendor_id(), found.product_id()));
    let known = |text: Option<&str>| text.filter(|t| !t.is_empty()).map(str::to_owned);
    info.serial_number = known(found.serial_number());
    info.manufacturer = known(found.manufacturer_string());
    info.product = known(found.product_string());
    info.report_lengths = report_lengths(&path);
    Some(info)
}

#[cfg(feature = "hid")]
pub(super) fn list() -> Result<Vec<DeviceInfo>, TransportError> {
    let api = hidapi::HidApi::new();
    let api = api.map_err(|error| TransportError::System(error.to_string()))?;
    let mut found: Vec<DeviceInfo> = api.device_list().filter_map(entry_of).collect();
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found.dedup_by(|a, b| a.path == b.path);
    Ok(found)
}
