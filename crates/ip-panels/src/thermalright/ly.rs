//! The LY and LY1 messages (`TDT:963-1011`, `:1136-1193`, `:1400-1459`).

use ip_transport::UsbId;

use super::{LY_USB_ID, LY1_USB_ID};

const PACKET: usize = 512;
const HEADER: usize = 16;
/// Bytes of picture in a packet.
const BLOCK: usize = PACKET - HEADER;

/// Which of the two chips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LyChip {
    /// 0416:5408.
    Ly,
    /// 0416:5409.
    Ly1,
}

impl LyChip {
    pub(super) fn usb_id(self) -> UsbId {
        match self {
            Self::Ly => LY_USB_ID,
            Self::Ly1 => LY1_USB_ID,
        }
    }

    /// Length asked for in the answer and in each acknowledgement. The 511 of
    /// the LY1 is that of the C#; the transport reads whole packets.
    pub(super) fn answer_length(self) -> usize {
        match self {
            Self::Ly => PACKET,
            Self::Ly1 => PACKET - 1,
        }
    }
}

/// The message that opens a panel: 2048 bytes for the LY, 512 for the LY1.
#[must_use]
pub fn ly_init(chip: LyChip) -> Vec<u8> {
    let length = match chip {
        LyChip::Ly => 4 * PACKET,
        LyChip::Ly1 => PACKET,
    };
    let mut message = vec![0; length];
    message[..2].copy_from_slice(&[0x02, 0xff]);
    message[8] = 0x01;
    message
}

/// A picture as packets of 16 bytes of header and 496 of `data`. The LY adds
/// empty packets up to a multiple of four, which its count leaves out.
#[must_use]
pub fn ly_message(chip: LyChip, data: &[u8]) -> Vec<u8> {
    let blocks = data.len().div_ceil(BLOCK);
    let (kind, packets) = match chip {
        LyChip::Ly => (0x01, blocks.next_multiple_of(4)),
        LyChip::Ly1 => (0x02, blocks),
    };
    let mut message = vec![0; packets * PACKET];
    // A picture of 230,000 bytes at most: the counts fit their fields.
    let total = (data.len() as u32).to_le_bytes();
    let count = (blocks as u16).to_le_bytes();
    for (index, (packet, block)) in message
        .chunks_mut(PACKET)
        .zip(data.chunks(BLOCK))
        .enumerate()
    {
        packet[..2].copy_from_slice(&[0x01, 0xff]);
        packet[2..6].copy_from_slice(&total);
        packet[6..8].copy_from_slice(&(block.len() as u16).to_le_bytes());
        packet[8] = kind;
        packet[9..11].copy_from_slice(&count);
        packet[11..13].copy_from_slice(&(index as u16).to_le_bytes());
        packet[HEADER..HEADER + block.len()].copy_from_slice(block);
    }
    message
}
