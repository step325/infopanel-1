//! SCSI pass-through.

use crate::{Timeout, TransportError};

/// Direction and data of a SCSI command.
#[derive(Debug)]
pub enum ScsiData<'a> {
    /// No data phase.
    None,
    /// The device fills the buffer.
    In(&'a mut [u8]),
    /// The data goes to the device.
    Out(&'a [u8]),
}

/// Strings of the storage descriptor of a disk.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScsiDescriptor {
    /// Vendor identification (`USBLCD` for the panels).
    pub vendor: String,
    /// Product identification.
    pub product: String,
}

/// An open mass storage device.
pub trait ScsiTransport: Send {
    /// Reads the descriptor. A disk number can pass to another disk, so a driver
    /// checks it before sending any command.
    fn describe(&mut self, timeout: Timeout) -> Result<ScsiDescriptor, TransportError>;

    /// Runs one command and returns the data bytes moved. A status other than
    /// good is [`TransportError::ScsiStatus`].
    fn execute(
        &mut self,
        cdb: &[u8],
        data: ScsiData<'_>,
        timeout: Timeout,
    ) -> Result<usize, TransportError>;
}
