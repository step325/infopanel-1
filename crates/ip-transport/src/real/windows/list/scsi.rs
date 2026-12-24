//! The disks, with the strings of their storage descriptor. Listing them asks
//! for no access, so it works without being an administrator; opening does not.

use crate::{DeviceInfo, TransportError};

#[cfg(not(feature = "scsi"))]
pub(super) fn list() -> Result<Vec<DeviceInfo>, TransportError> {
    Err(TransportError::Unsupported)
}

#[cfg(feature = "scsi")]
fn entry_of(path: &str) -> Option<DeviceInfo> {
    use std::os::windows::fs::OpenOptionsExt;

    use crate::TransportKind;
    use crate::real::windows::cfgmgr::{Tree, instance_of};
    use crate::real::windows::ioctl::{drive_number, storage_descriptor};
    use crate::system::{DeviceTree, entry, scsi_instance_id, serial_of};

    let id = instance_of(path)?;
    let mut options = std::fs::OpenOptions::new();
    let file = options.access_mode(0).share_mode(3).open(path).ok()?;
    let strings = storage_descriptor(&file).ok()?;
    let drive = format!(r"\\.\PhysicalDrive{}", drive_number(&file).ok()?);
    let mut info = entry(&Tree, TransportKind::Scsi, &id, &drive);
    info.instance_id = scsi_instance_id(&strings.vendor, &strings.product);
    // The storage driver is that of the USB device above the disk.
    let parent = info.parent_id.as_deref();
    info.driver = parent.and_then(|id| Tree.node(id)?.service);
    info.serial_number = parent.and_then(serial_of);
    info.manufacturer = Some(strings.vendor);
    info.product = Some(strings.product);
    Some(info)
}

#[cfg(feature = "scsi")]
pub(super) fn list() -> Result<Vec<DeviceInfo>, TransportError> {
    use windows_sys::core::GUID;

    use crate::real::windows::cfgmgr::interfaces;

    const DISK: GUID = GUID::from_u128(0x53f56307_b6bf_11d0_94f2_00a0c91efb8b);

    let disks = interfaces(&DISK);
    Ok(disks.iter().filter_map(|path| entry_of(path)).collect())
}
