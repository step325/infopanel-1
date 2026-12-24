//! The USB devices with a raw USB driver, as LibUsbDotNet lists them.

use crate::{DeviceInfo, TransportError};

#[cfg(not(feature = "bulk"))]
pub(super) fn list() -> Result<Vec<DeviceInfo>, TransportError> {
    Err(TransportError::Unsupported)
}

#[cfg(not(feature = "bulk"))]
pub(super) fn without_driver() -> Result<Vec<DeviceInfo>, TransportError> {
    Err(TransportError::Unsupported)
}

#[cfg(feature = "bulk")]
fn entry_of(found: &nusb::DeviceInfo) -> Option<DeviceInfo> {
    use crate::TransportKind;
    use crate::real::windows::cfgmgr::Tree;
    use crate::system::{entry, raw_usb_driver};

    let id = found.instance_id().to_string_lossy().into_owned();
    let driver = raw_usb_driver(&Tree, &id)?;
    let mut info = entry(&Tree, TransportKind::Bulk, &id, &id);
    info.driver = Some(driver);
    info.serial_number = found.serial_number().map(str::to_owned);
    info.manufacturer = found.manufacturer_string().map(str::to_owned);
    info.product = found.product_string().map(str::to_owned);
    Some(info)
}

#[cfg(feature = "bulk")]
fn connected() -> Result<impl Iterator<Item = nusb::DeviceInfo>, TransportError> {
    use nusb::MaybeFuture;

    let failed = |error: nusb::Error| TransportError::System(error.to_string());
    nusb::list_devices().wait().map_err(failed)
}

#[cfg(feature = "bulk")]
pub(super) fn list() -> Result<Vec<DeviceInfo>, TransportError> {
    Ok(connected()?.filter_map(|found| entry_of(&found)).collect())
}

/// The entry of a device no raw USB driver serves, with the service it has.
#[cfg(feature = "bulk")]
fn orphan_of(found: &nusb::DeviceInfo) -> Option<DeviceInfo> {
    use crate::TransportKind;
    use crate::real::windows::cfgmgr::Tree;
    use crate::system::{entry, raw_usb_driver};

    let id = found.instance_id().to_string_lossy().into_owned();
    if raw_usb_driver(&Tree, &id).is_some() {
        return None;
    }
    Some(entry(&Tree, TransportKind::Bulk, &id, &id))
}

#[cfg(feature = "bulk")]
pub(super) fn without_driver() -> Result<Vec<DeviceInfo>, TransportError> {
    Ok(connected()?.filter_map(|found| orphan_of(&found)).collect())
}
