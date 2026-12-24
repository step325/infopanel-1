//! The ALi messages and answer (`TDT:1477-1586`).

use super::identity::hexadecimal;
use super::{Identity, ThermalrightModel};

const HEADER: usize = 16;
const INIT_ZEROS: usize = 1024;
/// Bytes 0 to 7 of every message, byte 1 aside.
const fn header(command: u8) -> [u8; HEADER] {
    let mut header = [0; HEADER];
    [header[0], header[1], header[2]] = [0xf5, command, 0x01];
    [header[4], header[5], header[6], header[7]] = [0xbc, 0xff, 0xb6, 0xc8];
    header
}
/// Device type of the 320x240; 101 and 102 are square.
const WIDE: u8 = 54;

/// The 1040 bytes that open an ALi panel.
#[must_use]
pub fn ali_init() -> Vec<u8> {
    let mut message = header(0).to_vec();
    message[13] = 0x04;
    message.resize(HEADER + INIT_ZEROS, 0);
    message
}

/// One picture: 16 bytes of header, with the length, and the RGB565 pixels. The
/// C# declares 204,800 bytes to a silent 320x240 panel and sends old memory.
#[must_use]
pub fn ali_message(pixels: &[u8]) -> Vec<u8> {
    let mut message = header(1).to_vec();
    message[12..].copy_from_slice(&(pixels.len() as u32).to_le_bytes());
    message.extend_from_slice(pixels);
    message
}

/// Who answered; no answer leaves the saved model.
pub(super) fn identify(reply: Option<&[u8]>, saved: &'static ThermalrightModel) -> Identity {
    let name = reply.and_then(|r| r.first()).map(|&kind| match kind {
        WIDE => "AliVision320x240",
        _ => "AliVision320x320",
    });
    let model = name.and_then(ThermalrightModel::from_enum_name);
    Identity {
        model: model.unwrap_or(saved),
        serial_number: reply.and_then(|r| r.get(10..14)).map(hexadecimal),
        details: None,
    }
}
