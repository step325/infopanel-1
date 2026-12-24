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
