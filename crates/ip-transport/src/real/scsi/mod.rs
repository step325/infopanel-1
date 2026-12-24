//! SCSI pass-through: `IOCTL_SCSI_PASS_THROUGH_DIRECT` on Windows, `SG_IO` on
//! Linux. Each has its own deadline, kept by the system.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub(super) use linux::open;
#[cfg(windows)]
pub(super) use windows::open;
