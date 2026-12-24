//! The serial ports: `PNPDeviceID` and COM name, as `Win32_SerialPort` says.

use crate::{DeviceInfo, TransportError};

#[cfg(not(feature = "serial"))]
pub(super) fn list() -> Result<Vec<DeviceInfo>, TransportError> {
    Err(TransportError::Unsupported)
}

#[cfg(feature = "serial")]
pub(super) fn list() -> Result<Vec<DeviceInfo>, TransportError> {
    use windows_sys::core::GUID;

    use crate::TransportKind;
    use crate::real::windows::cfgmgr::{Tree, instance_of, interfaces};
    use crate::real::windows::registry::port_name;
    use crate::system::{entry, serial_of};

    const COMPORT: GUID = GUID::from_u128(0x86e0d1e0_8089_11d0_9ce4_08003e301f73);

    let ports = interfaces(&COMPORT).into_iter().filter_map(|path| {
        let id = instance_of(&path)?;
        let port = port_name(&id)?;
        let mut info = entry(&Tree, TransportKind::Serial, &id, &port);
        info.serial_number = info.parent_id.as_deref().and_then(serial_of);
        Some(info)
    });
    Ok(ports.collect())
}
