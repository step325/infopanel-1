//! What is asked of Windows directly: the device tree, the interfaces and the
//! controls of a handle.

mod cfgmgr;
#[cfg(feature = "hid")]
mod hid_caps;
#[cfg(feature = "scsi")]
mod ioctl;
mod list;
#[cfg(feature = "hid")]
mod overlapped;
#[cfg(feature = "serial")]
mod registry;

#[cfg(feature = "scsi")]
pub(crate) use ioctl::{io_control, storage_descriptor};
pub(super) use list::{list, without_usb_driver};
#[cfg(feature = "hid")]
pub(super) use overlapped::Deadlined;
