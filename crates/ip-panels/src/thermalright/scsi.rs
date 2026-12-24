//! The SCSI commands of the `USBLCD` disks (`ScsiPanelDevice.cs:248-345`).
//!
//! DOUBT, never settled on hardware: the block of a command is 20 bytes, the
//! last four a CRC-32. A USB mass storage command carries 16 at most, and the
//! `SCSI_PASS_THROUGH_DIRECT` structure of Windows has room for 16, so the C#
//! declares 20 and lets the CRC spill past it. Either the CRC never reaches the
//! panel or the system refuses the whole command; no SCSI panel is reported to
//! work, on Windows or on the Linux port. The 20 bytes are kept as the C# has
//! them. Whoever writes the Windows transport must lay the structure out as
//! there: 92 bytes, the sense data at 60, the block at 36 over bytes 52 to 55.

const POLY: u32 = 0xedb8_8320;
const BLOCK: usize = 20;
/// Bytes covered by the CRC.
const CHECKED: usize = 16;

/// Asks who the panel is and whether it has booted.
pub(super) const POLL: u32 = 0xf5;
/// Starts the display.
pub(super) const INIT: u32 = 0x1f5;
/// A block of a picture; its number is the high byte.
const PICTURE: u32 = 0x1_01f5;
/// Bytes of the answer to the poll, of the init and of a block of a small panel.
pub(super) const SMALL_BLOCK: usize = 0xe100;
const LARGE_BLOCK: usize = 0x1_0000;
/// 320x240: above it the blocks are large.
const SMALL_PIXELS: u32 = 76_800;

/// The common CRC-32.
#[must_use]
pub fn crc32(data: &[u8]) -> u32 {
    let crc = data.iter().fold(u32::MAX, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |crc, _| {
            (crc >> 1) ^ (POLY & (crc & 1).wrapping_neg())
        })
    });
    !crc
}

/// The block of a command that moves `length` bytes.
#[must_use]
pub fn scsi_cdb(command: u32, length: u32) -> [u8; BLOCK] {
    let mut block = [0; BLOCK];
    block[..4].copy_from_slice(&command.to_le_bytes());
    block[12..CHECKED].copy_from_slice(&length.to_le_bytes());
    let crc = crc32(&block[..CHECKED]);
    block[CHECKED..].copy_from_slice(&crc.to_le_bytes());
    block
}

/// The command of the block number `index` of a picture, four at most.
pub(super) fn picture_command(index: u32) -> u32 {
    PICTURE | (index << 24)
}

/// Bytes of each block of a picture of so many pixels.
pub(super) fn block_size(pixels: u32) -> usize {
    match pixels <= SMALL_PIXELS {
        true => SMALL_BLOCK,
        false => LARGE_BLOCK,
    }
}

/// The size the first byte of the answer to the poll stands for.
pub(super) fn resolution(byte: u8) -> Option<(u32, u32)> {
    Some(match byte {
        0x24 => (240, 240),
        0x32 | 0x33 => (320, 240),
        0x64 | 0x65 => (320, 320),
        _ => return None,
    })
}
