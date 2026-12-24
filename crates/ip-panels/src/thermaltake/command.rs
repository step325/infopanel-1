//! The reports of the panels (`ThermaltakeHidDevice.cs:115-240`).

use crate::PanelError;

/// Bytes of a report, without its number.
pub(super) const REPORT: usize = 1024;
const MARKER: u8 = 0x5a;
/// What the length byte counts besides the text.
const FRAMING: usize = 5;
const HEADER: usize = 24;
/// Bytes of picture in a report.
const BLOCK: usize = REPORT - HEADER;

/// One command report: `5A 00`, length, the text, its sum, `5A 00` and zeros.
/// `number` is the `SeqNumber` of the opening, `date` in Unix milliseconds.
#[must_use]
pub fn command_packet(command: &str, number: u32, date: u64, body: Option<&str>) -> Vec<u8> {
    let mut text = format!("{command}\r\nSeqNumber={number}\r\nDate={date}\r\n");
    if let Some(body) = body {
        let length = body.len();
        text += &format!("ContentType=json\r\nContentLength={length}\r\n");
    }
    text += "\r\n";
    text += body.unwrap_or_default();
    // One byte, as in the C#: no command comes near 250 bytes of text.
    let length = (text.len() + FRAMING) as u8;
    let sum = text.bytes().fold(length, u8::wrapping_add);
    let mut packet = vec![MARKER, 0, length];
    packet.extend_from_slice(text.as_bytes());
    packet.extend_from_slice(&[sum, MARKER, 0]);
    packet.resize(REPORT, 0);
    packet
}

/// A JPEG as whole reports of 1000 bytes of picture, counted high byte first.
/// The `03 FD` stays the same in a short last block, as in the C#.
pub fn jpeg_packets(data: &[u8]) -> Result<Vec<u8>, PanelError> {
    let blocks = data.len().div_ceil(BLOCK);
    let count = u16::try_from(blocks)
        .map_err(|_| PanelError::Message("picture of more than 65535 blocks"))?;
    let mut message = vec![0; blocks * REPORT];
    for (index, (report, block)) in
        (0_u16..).zip(message.chunks_mut(REPORT).zip(data.chunks(BLOCK)))
    {
        report[..4].copy_from_slice(&[0x5c, 0x03, 0xfd, 0x00]);
        report[4..6].copy_from_slice(&count.to_be_bytes());
        report[6..8].copy_from_slice(&index.to_be_bytes());
        report[8] = 0x01;
        report[HEADER..HEADER + block.len()].copy_from_slice(block);
    }
    Ok(message)
}

/// Whether a reply holds `200` among its printable characters and line ends, the
/// rest dropped and what is left joined (`ThermaltakeHidDevice.cs:163-193`).
/// Fewer than 4 bytes do not count. A `SeqNumber=200` sent back would pass too;
/// no answer of a panel is known to tell better.
pub(super) fn accepted(reply: &[u8]) -> bool {
    let kept: Vec<u8> = reply
        .iter()
        .copied()
        .filter(|&b| (32..=126).contains(&b) || b == b'\r' || b == b'\n')
        .collect();
    reply.len() > 3 && kept.windows(3).any(|w| w == b"200")
}
