//! The Trofeo messages and the reading of the answer to the init
//! (`HidPanelDevice.cs:73-245`, `TDT:1650-1735`).

use super::identity::hexadecimal;
use super::{Identity, Pixels, ThermalrightModel};

const MAGIC: [u8; 4] = [0xda, 0xdb, 0xdc, 0xdd];
const PACKET: usize = 512;
const HEADER: usize = 20;
const COMMAND_PICTURE: u8 = 2;
const HAS_SERIAL: u8 = 0x10;

/// The one report that opens a Trofeo panel.
#[must_use]
pub fn trofeo_init() -> [u8; PACKET] {
    let mut message = [0; PACKET];
    message[..4].copy_from_slice(&MAGIC);
    message[12] = 1;
    message
}

/// A picture as whole packets of 512 bytes: the header of 20, `data` and zeros.
/// HID sends each as a report, the bulk interface as a transfer.
#[must_use]
pub fn trofeo_message(model: &ThermalrightModel, data: &[u8]) -> Vec<u8> {
    let length = (HEADER + data.len()).div_ceil(PACKET) * PACKET;
    let mut message = vec![0; length];
    message[..4].copy_from_slice(&MAGIC);
    message[4] = COMMAND_PICTURE;
    message[6] = u8::from(model.pixels != Pixels::Jpeg);
    // The sizes of the table fit in two bytes.
    message[8..10].copy_from_slice(&(model.width as u16).to_le_bytes());
    message[10..12].copy_from_slice(&(model.height as u16).to_le_bytes());
    message[12] = 2;
    message[16..HEADER].copy_from_slice(&(data.len() as u32).to_le_bytes());
    message[HEADER..HEADER + data.len()].copy_from_slice(data);
    message
}

/// Who answered. An answer too short, or with a `PM` no model has, leaves the
/// saved model. The C# only warns of a wrong magic or acknowledgement.
pub(super) fn identify(reply: &[u8], saved: &'static ThermalrightModel) -> Identity {
    let found = match (reply.get(4), reply.get(5)) {
        (Some(&sub), Some(&pm)) => ThermalrightModel::by_hid_bytes(pm, sub),
        _ => None,
    };
    let serial = reply
        .get(19..35)
        .filter(|_| reply.get(15) == Some(&HAS_SERIAL));
    Identity {
        model: found.unwrap_or(saved),
        serial_number: serial.map(hexadecimal),
        details: None,
    }
}
