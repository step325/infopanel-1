//! `PanelLink`, the tags of the picture channel (`PanelLinkMessage.cs`).

use super::checksum::checksum;
use crate::PanelError;

const NAME: &[u8; 10] = b"PANEL-LINK";
const FORMAT_AT: usize = 12;
const FORMAT_MAX: usize = 256;
const CHECKED: usize = FORMAT_AT + FORMAT_MAX;
const TOTAL: usize = CHECKED + 2;

/// The meaning of a `PanelLink` tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelLinkKind {
    /// Starts the stream on `PanelLink` version 1.
    LegacyCommand1 = 1,
    /// Ends the stream on `PanelLink` version 1.
    LegacyCommand2 = 2,
    /// Resets the display; unused by InfoPanel.
    ResetDisplay = 3,
    /// Clears the screen; unused by InfoPanel.
    ClearScreen = 4,
    /// Starts the stream.
    StartMediaStream = 5,
    /// Ends the stream.
    EndMediaStream = 6,
}

/// The 270 bytes of one tag. `format` travels only with the two tags that start
/// a stream and is ignored by the others.
pub fn panel_link(kind: PanelLinkKind, format: &str) -> Result<[u8; TOTAL], PanelError> {
    let mut message = [0; TOTAL];
    message[..NAME.len()].copy_from_slice(NAME);
    message[10] = 1;
    message[11] = kind as u8;
    let starts = matches!(
        kind,
        PanelLinkKind::LegacyCommand1 | PanelLinkKind::StartMediaStream
    );
    if starts {
        let field = message[FORMAT_AT..CHECKED]
            .get_mut(..format.len())
            .ok_or(PanelError::Message("PanelLink format string too long"))?;
        field.copy_from_slice(format.as_bytes());
    }
    let sum = checksum(&message[..CHECKED]);
    message[CHECKED..].copy_from_slice(&sum.to_le_bytes());
    Ok(message)
}

/// The text describing the stream. In write-through mode the size is that of the
/// model, otherwise the one the panel reports; the pixels are the same.
#[must_use]
pub fn format_string(write_through: bool, width: u32, height: u32) -> String {
    let (media, pixels) = match write_through {
        true => ("image", "BGR16"),
        false => ("video", "RGB16"),
    };
    format!("{media}/x-raw, format={pixels}, width={width}, height={height}, framerate=0/1")
}
