//! USB bulk and control transfers over `nusb` (WinUSB, usbfs).

mod control;
mod endpoints;
mod halt;
mod transport;

use nusb::MaybeFuture;

use self::transport::Usb;
use crate::{BulkTransport, DeviceInfo, TransportError};

fn usb_error(error: nusb::Error) -> TransportError {
    match error.kind() {
        nusb::ErrorKind::Disconnected => TransportError::Disconnected,
        nusb::ErrorKind::PermissionDenied => TransportError::AccessDenied,
        nusb::ErrorKind::Unsupported => TransportError::Unsupported,
        _ => TransportError::System(error.to_string()),
    }
}

/// Whether `found` is the listed device.
fn is_listed(found: &nusb::DeviceInfo, info: &DeviceInfo) -> bool {
    #[cfg(windows)]
    return found.instance_id().eq_ignore_ascii_case(&info.path);
    #[cfg(target_os = "linux")]
    return found.sysfs_path().file_name() == std::path::Path::new(&info.path).file_name();
}

/// Selects configuration 1 if the interface asks for it; WinUSB cannot.
#[cfg(target_os = "linux")]
fn configure(device: &nusb::Device, interface: u8) -> Result<(), TransportError> {
    let active = device.active_configuration().ok();
    let active = active.map(|configuration| configuration.configuration_value());
    if crate::pipe::needs_configuration(active, interface) {
        device.set_configuration(1).wait().map_err(usb_error)?;
    }
    Ok(())
}

pub(super) fn open(
    info: &DeviceInfo,
    interface: u8,
) -> Result<Box<dyn BulkTransport>, TransportError> {
    let mut devices = nusb::list_devices().wait().map_err(usb_error)?;
    let found = devices.find(|found| is_listed(found, info));
    let found = found.ok_or(TransportError::Disconnected)?;
    let device = found.open().wait().map_err(usb_error)?;
    #[cfg(target_os = "linux")]
    configure(&device, interface)?;
    // No detach: an interface a kernel driver holds is refused.
    let claimed = device
        .claim_interface(interface)
        .wait()
        .map_err(usb_error)?;
    Ok(Box::new(Usb::new(device, claimed)))
}
