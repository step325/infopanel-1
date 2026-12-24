//! The configuration manager: the device tree and the device interfaces.
#![allow(unsafe_code)]

use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Get_Child, CM_Get_DevNode_PropertyW, CM_Get_Device_IDW, CM_Get_Sibling,
    CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CR_SUCCESS,
};
use windows_sys::Win32::Devices::Properties::{
    DEVPKEY_Device_InstanceId, DEVPKEY_Device_LocationInfo, DEVPKEY_Device_LocationPaths,
    DEVPKEY_Device_Parent, DEVPKEY_Device_Service, DEVPROPTYPE,
};
use windows_sys::Win32::Foundation::DEVPROPKEY;

use crate::system::{DeviceNode, DeviceTree};

/// UTF-16 units of the longest property read; identifiers are under 200.
const PROPERTY: usize = 1024;

pub(super) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// The strings of a list of zero-terminated strings.
pub(super) fn strings(list: &[u16]) -> Vec<String> {
    let parts = list
        .split(|&unit| unit == 0)
        .filter(|part| !part.is_empty());
    parts.map(String::from_utf16_lossy).collect()
}

/// The handle of the node of an instance identifier.
pub(super) fn locate(instance_id: &str) -> Option<u32> {
    let id = wide(instance_id);
    let mut node = 0;
    // SAFETY: `id` is zero-terminated and alive; `node` is a valid `u32`.
    let code = unsafe { CM_Locate_DevNodeW(&mut node, id.as_ptr(), CM_LOCATE_DEVNODE_NORMAL) };
    (code == CR_SUCCESS).then_some(node)
}

/// A string or string list property of a node.
fn property(node: u32, key: &DEVPROPKEY) -> Vec<String> {
    let mut buffer = [0u16; PROPERTY];
    let mut size = (PROPERTY * 2) as u32;
    let mut kind: DEVPROPTYPE = 0;
    // SAFETY: `size` is the length in bytes of `buffer`, which the call does not
    // exceed; the other pointers are to live values of the types it expects.
    let code = unsafe {
        let to = buffer.as_mut_ptr().cast();
        CM_Get_DevNode_PropertyW(node, key, &mut kind, to, &mut size, 0)
    };
    match code == CR_SUCCESS {
        true => strings(&buffer[..(size as usize / 2).min(PROPERTY)]),
        false => Vec::new(),
    }
}

fn identifier(node: u32) -> Option<String> {
    let mut buffer = [0u16; PROPERTY];
    // SAFETY: the length given is that of `buffer`.
    let code = unsafe { CM_Get_Device_IDW(node, buffer.as_mut_ptr(), PROPERTY as u32, 0) };
    (code == CR_SUCCESS).then(|| strings(&buffer).into_iter().next())?
}

fn first_child(node: u32) -> Option<u32> {
    let mut child = 0;
    // SAFETY: `child` is a valid `u32`.
    let code = unsafe { CM_Get_Child(&mut child, node, 0) };
    (code == CR_SUCCESS).then_some(child)
}

fn sibling(node: u32) -> Option<u32> {
    let mut next = 0;
    // SAFETY: `next` is a valid `u32`.
    let code = unsafe { CM_Get_Sibling(&mut next, node, 0) };
    (code == CR_SUCCESS).then_some(next)
}

/// The device tree of this computer.
pub(super) struct Tree;

impl DeviceTree for Tree {
    fn node(&self, instance_id: &str) -> Option<DeviceNode> {
        let node = locate(instance_id)?;
        let first = |key| property(node, &key).into_iter().next();
        Some(DeviceNode {
            instance_id: first(DEVPKEY_Device_InstanceId)?,
            parent: first(DEVPKEY_Device_Parent),
            location: first(DEVPKEY_Device_LocationInfo),
            location_path: first(DEVPKEY_Device_LocationPaths),
            service: first(DEVPKEY_Device_Service),
        })
    }

    fn children(&self, instance_id: &str) -> Vec<String> {
        let first = locate(instance_id).and_then(first_child);
        let all = std::iter::successors(first, |&node| sibling(node));
        all.filter_map(identifier).collect()
    }
}

/// The paths of the interfaces of a class that are present.
#[cfg(any(feature = "serial", feature = "scsi"))]
pub(super) fn interfaces(class: &windows_sys::core::GUID) -> Vec<String> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::{
        CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
        CM_Get_Device_Interface_ListW,
    };

    use std::ptr;

    let mut length = 0;
    let present = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
    // SAFETY: `class` and `length` are live; a null identifier asks for all.
    let code =
        unsafe { CM_Get_Device_Interface_List_SizeW(&mut length, class, ptr::null(), present) };
    if code != CR_SUCCESS {
        return Vec::new();
    }
    let mut list = vec![0u16; length as usize];
    // SAFETY: the length given is that of `list`.
    let code = unsafe {
        CM_Get_Device_Interface_ListW(class, ptr::null(), list.as_mut_ptr(), length, present)
    };
    match code == CR_SUCCESS {
        true => strings(&list),
        false => Vec::new(),
    }
}

/// The instance identifier of the device of an interface path.
#[cfg(any(feature = "hid", feature = "serial", feature = "scsi"))]
pub(super) fn instance_of(path: &str) -> Option<String> {
    use windows_sys::Win32::Devices::DeviceAndDriverInstallation::CM_Get_Device_Interface_PropertyW;

    let path = wide(path);
    let mut buffer = [0u16; PROPERTY];
    let mut size = (PROPERTY * 2) as u32;
    let mut kind: DEVPROPTYPE = 0;
    // SAFETY: `path` is zero-terminated; `size` is the length in bytes of
    // `buffer`; the other pointers are to live values.
    let code = unsafe {
        let key = &DEVPKEY_Device_InstanceId;
        let to = buffer.as_mut_ptr().cast();
        CM_Get_Device_Interface_PropertyW(path.as_ptr(), key, &mut kind, to, &mut size, 0)
    };
    (code == CR_SUCCESS).then(|| strings(&buffer).into_iter().next())?
}
