//! The 100-byte reply to `GetPanelInfo` (`BeadaPanelParser.cs`).

use super::BeadaModel;

const REPLY: usize = 100;

/// What a panel says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeadaPanelInfo {
    /// Firmware version.
    pub firmware_version: u16,
    /// Version of the picture protocol; 1 changes tags and brightness.
    pub panel_link_version: u8,
    /// Version of the command protocol.
    pub status_link_version: u8,
    /// Platform code; 1 and 2 select the write-through mode.
    pub platform: u8,
    /// Row of the model database.
    pub model: &'static BeadaModel,
    /// Serial number, empty unless made of ASCII letters and digits.
    pub serial_number: String,
    /// Reported width.
    pub resolution_x: u16,
    /// Reported height.
    pub resolution_y: u16,
    /// Size of the storage in KiB.
    pub storage_size_kb: u32,
    /// Highest brightness.
    pub max_brightness: u8,
    /// Brightness now.
    pub current_brightness: u8,
}

/// The serial field, trimmed of NULs and then of white space as the C# does.
fn serial(field: &[u8]) -> String {
    // .NET reads a byte above 127 as `?`, which is not alphanumeric either.
    let ascii: String = field
        .iter()
        .map(|&byte| if byte.is_ascii() { byte as char } else { '?' })
        .collect();
    let trimmed = ascii.trim_matches('\0').trim_matches(is_dotnet_space);
    match trimmed.chars().all(|c| c.is_ascii_alphanumeric()) {
        true => trimmed.to_owned(),
        false => String::new(),
    }
}

/// The ASCII characters `char.IsWhiteSpace` accepts.
fn is_dotnet_space(c: char) -> bool {
    matches!(c, '\t'..='\r' | ' ')
}

/// Reads a reply; none if it is short, is not a reply to `GetPanelInfo` or names
/// an unknown model. Version, length and check value are not verified.
#[must_use]
pub fn parse_panel_info(reply: &[u8]) -> Option<BeadaPanelInfo> {
    let reply = reply.first_chunk::<REPLY>()?;
    if !reply.starts_with(b"STATUS-LINK") || reply[12] != 1 {
        return None;
    }
    let word = |at: usize| u16::from_le_bytes([reply[at], reply[at + 1]]);
    Some(BeadaPanelInfo {
        firmware_version: word(20),
        panel_link_version: reply[22],
        status_link_version: reply[23],
        platform: reply[24],
        model: BeadaModel::by_code(reply[25])?,
        serial_number: serial(&reply[26..90]),
        resolution_x: word(90),
        resolution_y: word(92),
        storage_size_kb: u32::from(word(94)) | u32::from(word(96)) << 16,
        max_brightness: reply[98],
        current_brightness: reply[99],
    })
}
