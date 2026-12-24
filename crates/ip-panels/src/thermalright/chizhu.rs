//! The ChiZhu messages and the reading of the answer to the init
//! (`TDT:82-134`, `:743-846`).

use super::identity::hexadecimal;
use super::{Identity, Pixels, ThermalrightModel};
use crate::PanelError;

const MAGIC: [u8; 4] = [0x12, 0x34, 0x56, 0x78];
const HEADER: usize = 64;
const COMMAND_JPEG: u32 = 2;
const COMMAND_RGB565: u32 = 3;
const BOOTING: [u8; 4] = [0xa1, 0xa2, 0xa3, 0xa4];
const HAS_SERIAL: u8 = 0x10;

/// The 64 bytes that open a ChiZhu panel.
#[must_use]
pub fn chizhu_init() -> [u8; HEADER] {
    let mut message = [0; HEADER];
    message[..4].copy_from_slice(&MAGIC);
    message[56] = 1;
    message
}

/// The one transfer of a picture: a header of 64 bytes, then `data`.
#[must_use]
pub fn chizhu_packet(model: &ThermalrightModel, data: &[u8]) -> Vec<u8> {
    let command = match model.pixels {
        Pixels::Jpeg => COMMAND_JPEG,
        Pixels::Rgb565 | Pixels::Rgb565BigEndian => COMMAND_RGB565,
    };
    let mut packet = vec![0; HEADER];
    packet[..4].copy_from_slice(&MAGIC);
    // `data` is a picture, far from the four bytes of a length.
    let length = data.len() as u32;
    let fields = [(4, command), (8, model.width), (12, model.height)];
    // The frame type stays that of a picture for RGB565 too.
    for (at, value) in fields.into_iter().chain([(56, 2), (60, length)]) {
        packet[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    packet.extend_from_slice(data);
    packet
}

pub(super) fn is_booting(reply: &[u8]) -> bool {
    reply.get(4..8) == Some(&BOOTING[..])
}

/// Bytes 4 to 19 up to the first zero. The C# trims only the last zeros, so the
/// 0x10 of byte 17 spoils the identifier of a panel that sends a serial number.
fn identifier(reply: &[u8]) -> Option<String> {
    let zone = reply.get(4..reply.len().min(20))?;
    let text = zone.split(|&byte| byte == 0).next()?;
    (reply.len() >= 12 && !text.is_empty()).then(|| String::from_utf8_lossy(text).into_owned())
}

/// The model of an answer, in the three steps of `TDT:773-820`; `saved` is what
/// is left of the settings when the answer is too short to say anything.
fn model_of(
    reply: &[u8],
    saved: Option<&'static ThermalrightModel>,
) -> Option<&'static ThermalrightModel> {
    let (pm, sub) = (reply.get(24).copied(), reply.get(28).copied());
    let identifier = identifier(reply);
    let mut found = saved;
    if let (Some(identifier), Some(sub)) = (&identifier, sub) {
        found = ThermalrightModel::by_identifier_and_sub(identifier, sub);
    }
    if let (None, Some(pm), Some(sub)) = (found, pm, sub) {
        found = ThermalrightModel::by_chizhu_bytes(pm, sub);
    }
    // The C# goes on with the size of the saved model and JPEG pictures; the
    // saved model is kept whole instead.
    found
        .or_else(|| ThermalrightModel::by_identifier(identifier.as_deref()?))
        .or(saved)
}

fn details(reply: &[u8]) -> String {
    let at = |position: usize| reply.get(position).copied().unwrap_or(0);
    format!(
        "PM=0x{:02X} SUB=0x{:02X} Flags=0x{:02X} Disp={:02X}/{:02X}/{:02X}",
        at(24),
        at(28),
        at(20),
        at(32),
        at(36),
        at(40)
    )
}

/// Who answered, or why nothing can be sent to it.
pub(super) fn identify(
    reply: Option<&[u8]>,
    saved: Option<&'static ThermalrightModel>,
) -> Result<Identity, PanelError> {
    let model = reply.map_or(saved, |reply| model_of(reply, saved));
    let Some(model) = model else {
        let heard = reply.map_or_else(
            || "no answer".to_owned(),
            |reply| {
                let identifier = identifier(reply).unwrap_or_default();
                format!("{identifier} {}", details(reply))
            },
        );
        return Err(PanelError::UnknownModel(heard));
    };
    let serial = reply
        .filter(|reply| reply.get(17) == Some(&HAS_SERIAL))
        .and_then(|reply| reply.get(21..37));
    Ok(Identity {
        model,
        serial_number: serial.map(hexadecimal),
        details: reply.map(details),
    })
}
