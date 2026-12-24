//! The bytes of the Jungle Leopard commands and of its pictures
//! (`JLD:102-126`, `:223-250`).

use crate::PanelError;

pub(super) const LIGHT: u8 = 0x03;
pub(super) const DEVICE_INFO: u8 = 0x06;
pub(super) const KEEP_ALIVE: u8 = 0x11;
pub(super) const CLOSE: u8 = 0x21;

/// Flushes the parser of the panel at the opening.
pub(super) const PIPELINE_RESET: [u8; 8] = [0xff, 0xd9, 0xff, 0xd9, 0, 0, 0, 0];
/// Ends a picture.
pub(super) const TERMINATOR: [u8; 4] = [0xff, 0xd9, 0xff, 0xd9];

/// The sum of the bytes, modulo 65536; not a CRC.
fn sum(bytes: &[u8]) -> u16 {
    bytes
        .iter()
        .fold(0, |sum, &byte| sum.wrapping_add(u16::from(byte)))
}

fn summed(mut bytes: Vec<u8>) -> Vec<u8> {
    let sum = sum(&bytes);
    bytes.extend(sum.to_le_bytes());
    bytes
}

/// `55 AA`, the whole length, the command, its payload and the sum.
#[must_use]
pub fn jl_command(command: u8, payload: &[u8]) -> Vec<u8> {
    // Truncated as the C# does; no command is that long.
    let length = (payload.len() + 7) as u16;
    let [low, high] = length.to_le_bytes();
    let head = [0x55, 0xaa, low, high, command];
    summed([&head, payload].concat())
}

/// The envelope of a picture: its length, the file and the sum of both.
pub fn jl_envelope(jpeg: &[u8]) -> Result<Vec<u8>, PanelError> {
    let length = u32::try_from(jpeg.len());
    let length = length.map_err(|_| PanelError::Message("picture of 4 GiB or more"))?;
    Ok(summed([&length.to_le_bytes()[..], jpeg].concat()))
}
