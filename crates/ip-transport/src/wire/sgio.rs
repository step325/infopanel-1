//! `sg_io_hdr_t` of the `SG_IO` ioctl on x86-64 (`linux/sg.h`), filled as the
//! Linux port does (`SgIoScsiTransport.cs`).

use super::Direction;
use crate::{Timeout, TransportError};

const HEADER: usize = 88;
const SENSE_LENGTH: u8 = 32;
const DID_NO_CONNECT: u16 = 1;
const DID_TIME_OUT: u16 = 3;

/// Addresses of the three buffers of a command.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SgPointers {
    /// The data.
    pub data: u64,
    /// The command block.
    pub command: u64,
    /// The sense data.
    pub sense: u64,
}

fn put(header: &mut [u8], at: usize, bytes: &[u8]) {
    header[at..at + bytes.len()].copy_from_slice(bytes);
}

/// The header of one command of `command_length` bytes.
#[must_use]
pub fn sg_header(
    command_length: u8,
    data_length: u32,
    direction: Direction,
    pointers: SgPointers,
    timeout: Timeout,
) -> [u8; HEADER] {
    let mut header = [0; HEADER];
    put(&mut header, 0, &i32::from(b'S').to_le_bytes());
    let code: i32 = match direction {
        _ if data_length == 0 => -1,
        Direction::None => -1,
        Direction::Out => -2,
        Direction::In => -3,
    };
    put(&mut header, 4, &code.to_le_bytes());
    header[8] = command_length;
    header[9] = SENSE_LENGTH;
    put(&mut header, 12, &data_length.to_le_bytes());
    put(&mut header, 16, &pointers.data.to_le_bytes());
    put(&mut header, 24, &pointers.command.to_le_bytes());
    put(&mut header, 32, &pointers.sense.to_le_bytes());
    put(&mut header, 40, &timeout.as_millis().to_le_bytes());
    header
}

/// What the kernel wrote back: the bytes moved, or why the command failed.
pub fn sg_outcome(
    header: &[u8; HEADER],
    sense: &[u8],
    data_length: usize,
) -> Result<usize, TransportError> {
    let at = |index: usize| sense.get(index).copied().unwrap_or_default();
    if header[64] != 0 {
        return Err(TransportError::ScsiStatus {
            status: header[64],
            sense_key: at(2) & 0x0f,
            asc: at(12),
            ascq: at(13),
        });
    }
    let left = u32::from_le_bytes([header[72], header[73], header[74], header[75]]);
    let moved = data_length.saturating_sub(left as usize);
    let host = u16::from_le_bytes([header[68], header[69]]);
    let driver = u16::from_le_bytes([header[70], header[71]]);
    match (host, driver) {
        (0, 0) => Ok(moved),
        (DID_NO_CONNECT, _) => Err(TransportError::Disconnected),
        (DID_TIME_OUT, _) => Err(TransportError::Timeout { transferred: moved }),
        _ => Err(TransportError::System(format!(
            "SCSI transport error, host {host:#06x} driver {driver:#06x}"
        ))),
    }
}
