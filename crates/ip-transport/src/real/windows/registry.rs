//! The one registry value read: the COM name of a port.
#![allow(unsafe_code)]

use std::ptr;

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Open_DevNode_Key, CM_REGISTRY_HARDWARE, CR_SUCCESS, RegDisposition_OpenExisting,
};
use windows_sys::Win32::System::Registry::{HKEY, KEY_READ, RegCloseKey, RegQueryValueExW};

use super::cfgmgr::{locate, strings, wide};

/// `PortName` of the hardware key of a device.
pub(super) fn port_name(instance_id: &str) -> Option<String> {
    let node = locate(instance_id)?;
    let mut key: HKEY = ptr::null_mut();
    let how = RegDisposition_OpenExisting;
    // SAFETY: `node` is a located node and `key` receives the handle.
    let code =
        unsafe { CM_Open_DevNode_Key(node, KEY_READ, 0, how, &mut key, CM_REGISTRY_HARDWARE) };
    if code != CR_SUCCESS {
        return None;
    }
    let name = wide("PortName");
    let mut value = [0u16; 64];
    let mut size = 128;
    // SAFETY: `name` is zero-terminated; `size` is the length in bytes of
    // `value`; the type is not asked for.
    let read = unsafe {
        let to = value.as_mut_ptr().cast();
        RegQueryValueExW(
            key,
            name.as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            to,
            &mut size,
        )
    };
    // SAFETY: `key` was opened above and is closed once.
    unsafe { RegCloseKey(key) };
    (read == 0).then(|| strings(&value).into_iter().next())?
}
