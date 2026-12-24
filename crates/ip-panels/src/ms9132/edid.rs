//! The EDID block of the panel behind the bridge (`MSD:231-266`).

/// Bytes of block 0.
pub(super) const BLOCK: usize = 128;

/// Offset of the preferred detailed timing.
const TIMING: usize = 0x36;

/// What is read of an EDID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdidInfo {
    /// Width and height of the preferred timing; none if either is zero.
    pub size: Option<(u32, u32)>,
    /// The monitor name descriptor.
    pub name: Option<String>,
}

/// One side of a timing: the low byte and the high nibble of a shared one.
///
/// The C# keeps two bits only of the nibble of the height (`MSD:245`), and reads
/// 1600 as 576; the whole nibble is taken here, as the Linux port does.
fn side(low: u8, shared: u8) -> u32 {
    u32::from(shared & 0xf0) << 4 | u32::from(low)
}

fn name_of(descriptor: &[u8]) -> Option<String> {
    if descriptor[0] != 0 || descriptor[1] != 0 || descriptor[3] != 0xfc {
        return None;
    }
    // .NET reads a byte above 127 as `?`.
    let text = descriptor[5..18].iter().map(|&byte| match byte.is_ascii() {
        true => char::from(byte),
        false => '?',
    });
    let text: String = text.take_while(|&letter| letter != '\n').collect();
    Some(text.trim().to_owned())
}

/// Reads a block; none if it does not begin as one. As in the C#, neither the
/// first byte nor the checksum is looked at.
#[must_use]
pub fn parse_edid(block: &[u8]) -> Option<EdidInfo> {
    let block = block.get(..BLOCK)?;
    if [block[1], block[2], block[6], block[7]] != [0xff, 0xff, 0xff, 0x00] {
        return None;
    }
    let width = side(block[TIMING + 2], block[TIMING + 4]);
    let height = side(block[TIMING + 5], block[TIMING + 7]);
    let size = (width > 0 && height > 0).then_some((width, height));
    let name = [0x48, 0x5a, 0x6c]
        .into_iter()
        .find_map(|at| name_of(&block[at..at + 18]))
        .filter(|name| !name.is_empty());
    Some(EdidInfo { size, name })
}

/// Which panel a native size belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdidFamily {
    /// Jonsbo DS339, 376x960.
    Ds339,
    /// Valkyrie V360, 320x240: another protocol, not driven here.
    ValkyrieV360,
    /// Any other size, the VMAX 4.6" among them.
    Vmax,
}

/// The rule of the Linux port (`VmaxPanelHelper.cs`).
#[must_use]
pub fn family(size: (u32, u32)) -> EdidFamily {
    match size {
        (376, 960) => EdidFamily::Ds339,
        (320, 240) => EdidFamily::ValkyrieV360,
        _ => EdidFamily::Vmax,
    }
}
