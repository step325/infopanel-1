//! Errors of the transports.

/// Why a transport operation failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TransportError {
    /// The deadline expired.
    #[error("deadline expired after {transferred} bytes")]
    Timeout {
        /// Bytes moved before the deadline.
        transferred: usize,
    },
    /// The device was unplugged or stopped answering the system.
    #[error("device disconnected")]
    Disconnected,
    /// The endpoint is halted and needs `clear_halt`.
    #[error("endpoint halted")]
    Stalled,
    /// Only part of the data left.
    #[error("only {written} of {expected} bytes written")]
    ShortWrite {
        /// Bytes to send.
        expected: usize,
        /// Bytes sent.
        written: usize,
    },
    /// The device sent more than the buffer holds; a bulk read never says so.
    #[error("{actual} bytes received, buffer of {capacity}")]
    Overflow {
        /// Size of the buffer.
        capacity: usize,
        /// Bytes the device sent.
        actual: usize,
    },
    /// The caller asked for something no device could do.
    #[error("invalid request: {0}")]
    InvalidRequest(&'static str),
    /// This device or system cannot do the operation.
    #[error("operation not supported by this device")]
    Unsupported,
    /// The system refused access to the device.
    #[error("access denied")]
    AccessDenied,
    /// A SCSI command ended with a status other than good.
    #[error("SCSI status {status:#04x}, sense {sense_key:#x}/{asc:#04x}/{ascq:#04x}")]
    ScsiStatus {
        /// SCSI status byte.
        status: u8,
        /// Low nibble of byte 2 of the sense data.
        sense_key: u8,
        /// Additional sense code.
        asc: u8,
        /// Additional sense code qualifier.
        ascq: u8,
    },
    /// Any other error of the system or of the library underneath.
    #[error("system error: {0}")]
    System(String),
}

/// `errno` of Linux for a device that is gone: EIO, ENXIO, ENODEV, ESHUTDOWN.
#[cfg(not(windows))]
const GONE: [i32; 4] = [5, 6, 19, 108];
/// Windows: `ERROR_NO_SUCH_DEVICE` and `ERROR_DEVICE_NOT_CONNECTED`.
#[cfg(windows)]
const GONE: [i32; 2] = [433, 1167];

impl TransportError {
    /// What an error of the system becomes.
    #[must_use]
    pub fn from_io(error: &std::io::Error) -> Self {
        use std::io::ErrorKind;
        if error
            .raw_os_error()
            .is_some_and(|code| GONE.contains(&code))
        {
            return Self::Disconnected;
        }
        match error.kind() {
            ErrorKind::PermissionDenied => Self::AccessDenied,
            ErrorKind::TimedOut => Self::Timeout { transferred: 0 },
            ErrorKind::BrokenPipe | ErrorKind::NotFound => Self::Disconnected,
            _ => Self::System(error.to_string()),
        }
    }
}
