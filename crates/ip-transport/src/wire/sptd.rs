//! `IOCTL_SCSI_PASS_THROUGH_DIRECT` on x64, laid out as `ScsiPanelDevice.cs`
//! does: the 56 bytes of the structure, 4 more for a block of 20 bytes, then 32
//! of sense data.

use super::Direction;
use crate::{Timeout, TransportError};

/// Bytes of the buffer handed to the system.
pub const SPTD_LENGTH: usize = 92;
const STRUCTURE: u16 = 56;
const COMMAND_AT: usize = 36;
/// The C# makes room for 20 bytes where the structure holds 16.
const LONGEST_COMMAND: usize = 20;
const SENSE_AT: usize = 60;
const SENSE_LENGTH: u8 = 32;

fn put(buffer: &mut [u8], at: usize, bytes: &[u8]) {
    buffer[at..at + bytes.len()].copy_from_slice(bytes);
}

/// The buffer of one command. `data_address` is where the data is.
pub fn sptd_buffer(
    cdb: &[u8],
    data_length: usize,
    direction: Direction,
    data_address: u64,
    timeout: Timeout,
) -> Result<[u8; SPTD_LENGTH], TransportError> {
    if cdb.is_empty() || cdb.len() > LONGEST_COMMAND {
        return Err(TransportError::InvalidRequest("command block length"));
    }
    let length =
        u32::try_from(data_length).map_err(|_| TransportError::InvalidRequest("data too long"))?;
    let mut buffer = [0; SPTD_LENGTH];
    put(&mut buffer, 0, &STRUCTURE.to_le_bytes());
    buffer[6] = cdb.len() as u8;
    buffer[7] = SENSE_LENGTH;
    buffer[8] = match direction {
        Direction::Out => 0,
        Direction::In => 1,
        Direction::None => 2,
    };
    put(&mut buffer, 12, &length.to_le_bytes());
    // Whole seconds, never zero.
    let seconds = timeout.as_millis().div_ceil(1000);
    put(&mut buffer, 16, &seconds.to_le_bytes());
    put(&mut buffer, 24, &data_address.to_le_bytes());
    put(&mut buffer, 32, &(SENSE_AT as u32).to_le_bytes());
    put(&mut buffer, COMMAND_AT, cdb);
    Ok(buffer)
}

/// What the system wrote back: the bytes moved, or the SCSI status.
pub fn sptd_outcome(buffer: &[u8; SPTD_LENGTH]) -> Result<usize, TransportError> {
    if buffer[2] != 0 {
        return Err(TransportError::ScsiStatus {
            status: buffer[2],
            sense_key: buffer[SENSE_AT + 2] & 0x0f,
            asc: buffer[SENSE_AT + 12],
            ascq: buffer[SENSE_AT + 13],
        });
    }
    let moved = [buffer[12], buffer[13], buffer[14], buffer[15]];
    Ok(u32::from_le_bytes(moved) as usize)
}
