//! Which panel an LY or LY1 answer is, and the size of its pictures
//! (`TDT:1028-1118`, `:1317-1365`). The C# only warns of a wrong header.

use super::identity::hexadecimal;
use super::{Identity, LyChip, ThermalrightModel};

/// Rows of the 9.16", of which some units show only 462.
const FULL_ROWS: u32 = 480;
const LARGEST: u32 = 4096;
/// Byte 20 of the 11.3".
const IS_113: u8 = 0x05;

/// Bytes 24 to 31, when both make sense.
fn reported(reply: &[u8]) -> Option<(u32, u32)> {
    let field = |at: usize| {
        let bytes = reply.get(at..at + 4)?.try_into().ok()?;
        let value = u32::from_le_bytes(bytes);
        (1..=LARGEST).contains(&value).then_some(value)
    };
    Some((field(24)?, field(28)?))
}

/// The LY models share their identifiers: byte 20 tells the 11.3" and the
/// height the v2 of the 9.16", which declares 599 rows and takes 480. The probe
/// of the C# also takes a byte 20 of 2 or 3 for a v2 (`HLP:486`); its
/// connection, followed here, does not.
fn variant(
    byte_20: Option<u8>,
    saved: &'static ThermalrightModel,
    reported: (u32, u32),
) -> (&'static ThermalrightModel, (u32, u32)) {
    let own = |model: &'static ThermalrightModel| (model, (model.width, model.height));
    let named = |name| ThermalrightModel::from_enum_name(name).unwrap_or(saved);
    match saved.enum_name {
        _ if byte_20 == Some(IS_113) => own(named("TrofeoVision113")),
        "TrofeoVision113" | "TrofeoVision916V2" => own(saved),
        "TrofeoVision916" if reported.1 != FULL_ROWS => own(named("TrofeoVision916V2")),
        _ => (saved, reported),
    }
}

/// Who answered, the size of its pictures and whether the flicker fix is offered
/// for them. The LY1 takes what the panel declares: a unit that declared 599
/// rows, like the v2 of the 9.16", would show a stretched picture.
pub(super) fn identify(
    chip: LyChip,
    reply: Option<&[u8]>,
    saved: &'static ThermalrightModel,
) -> (Identity, (u32, u32), Option<u32>) {
    let declared = reply.and_then(reported);
    let declared = declared.unwrap_or((saved.width, saved.height));
    let (model, size) = match chip {
        LyChip::Ly1 => (saved, declared),
        LyChip::Ly => variant(reply.and_then(|r| r.get(20).copied()), saved, declared),
    };
    let fixable = chip == LyChip::Ly && size.1 == FULL_ROWS && model.enum_name != "TrofeoVision113";
    let identity = Identity {
        model,
        serial_number: reply.and_then(|r| r.get(16..20)).map(hexadecimal),
        details: None,
    };
    (identity, size, fixable.then_some(462))
}
