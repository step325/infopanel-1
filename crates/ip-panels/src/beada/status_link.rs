//! `StatusLink`, the command channel (`StatusLinkMessage.cs`).

use super::checksum::checksum;
use crate::PanelError;

const NAME: &[u8; 11] = b"STATUS-LINK";
const HEADER: usize = 20;
/// The check value covers the header before it, never the payload.
const CHECKED: usize = 18;

/// The command of a `StatusLink` message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusLinkKind {
    /// Asks for the description of the panel.
    GetPanelInfo = 1,
    /// Resets the picture channel.
    PanelLinkReset = 2,
    /// Sets the backlight; the payload is one byte.
    SetBacklight = 3,
    /// Stores data on the panel; unused by InfoPanel.
    PushStorage = 4,
    /// Reads the clock of the panel; unused by InfoPanel.
    GetTime = 5,
    /// Sets the clock of the panel; unused by InfoPanel.
    SetTime = 6,
}

/// The bytes of one message: a 20-byte header, then the payload.
pub fn status_link(kind: StatusLinkKind, payload: &[u8]) -> Result<Vec<u8>, PanelError> {
    let total = u16::try_from(HEADER + payload.len())
        .map_err(|_| PanelError::Message("StatusLink payload too long"))?;
    let mut message = vec![0; HEADER];
    message[..NAME.len()].copy_from_slice(NAME);
    message[11] = 1;
    message[12] = kind as u8;
    message[16..CHECKED].copy_from_slice(&total.to_le_bytes());
    let sum = checksum(&message[..CHECKED]);
    message[CHECKED..].copy_from_slice(&sum.to_le_bytes());
    message.extend_from_slice(payload);
    Ok(message)
}
