//! What the errors of the system libraries mean where they lose the code of the
//! system: only their text is left, or a code means something else on a HID.

use std::io::Error;

use crate::TransportError;

/// `EPIPE` of Linux: the stall of an endpoint, on `hidraw`.
#[cfg(unix)]
const EPIPE: i32 = 32;

/// An error of the system met on a HID interface: a stall leaves the device
/// there, so it is not the broken pipe of a serial port.
#[must_use]
pub fn hid_io(error: &Error) -> TransportError {
    #[cfg(unix)]
    if error.raw_os_error() == Some(EPIPE) {
        return TransportError::Stalled;
    }
    TransportError::from_io(error)
}

/// The text of a `hidapi` error of Linux, which names the `errno` of a failed
/// feature report (`ioctl (GFEATURE): ENODEV: ...`); none if it says nothing
/// that is known.
#[must_use]
pub fn hid_message(message: &str) -> Option<TransportError> {
    // Its own words for a `poll` that finds the device gone.
    if message.contains("(device disconnected)") {
        return Some(TransportError::Disconnected);
    }
    message.split(": ").find_map(|part| match part {
        "EIO" | "ENXIO" | "ENODEV" | "ESHUTDOWN" => Some(TransportError::Disconnected),
        "EPIPE" => Some(TransportError::Stalled),
        "ETIMEDOUT" => Some(TransportError::Timeout { transferred: 0 }),
        "EACCES" | "EPERM" => Some(TransportError::AccessDenied),
        _ => None,
    })
}

/// The description of an error `serialport` calls unknown: on Linux it is the
/// fixed English text of `nix` for EIO, ENXIO or ENODEV; none for any other.
#[must_use]
pub fn port_description(description: &str) -> Option<TransportError> {
    let gone = ["I/O error", "No such device", "No such device or address"];
    gone.contains(&description)
        .then_some(TransportError::Disconnected)
}
