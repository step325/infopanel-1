//! The video modes of the chip and the choice of one.

use super::Ms9132Kind;

/// Width, height and mode index ("VIC") of the sizes the chip knows
/// (`MSD:95-106`).
const MODES: [(u32, u32, u8); 9] = [
    (480, 480, 143),
    (240, 320, 147),
    (320, 240, 148),
    (240, 240, 156),
    (480, 272, 159),
    (360, 960, 160),
    (376, 960, 171),
    (320, 960, 178),
    (600, 1600, 177),
];

/// A size and its mode index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Index of the timing.
    pub vic: u8,
}

/// The mode index of a size, if the chip has one.
#[must_use]
pub fn vic_for(width: u32, height: u32) -> Option<u8> {
    let found = MODES
        .iter()
        .find(|mode| (mode.0, mode.1) == (width, height));
    found.map(|mode| mode.2)
}

/// The mode to set for a panel whose EDID says `size`.
///
/// The DS339 driver follows the EDID when the chip has a mode for it
/// (`JonsboPanelDeviceTask.cs:320-343`); the VMAX one reads it and ignores it.
#[must_use]
pub fn choose_mode(kind: Ms9132Kind, size: Option<(u32, u32)>) -> Mode {
    let (width, height, vic) = match kind {
        Ms9132Kind::Ds339 => (376, 960, 171),
        Ms9132Kind::Vmax46 => return Mode::new(320, 960, 178),
    };
    size.and_then(|(w, h)| Some(Mode::new(w, h, vic_for(w, h)?)))
        .unwrap_or(Mode::new(width, height, vic))
}

impl Mode {
    fn new(width: u32, height: u32, vic: u8) -> Self {
        Self { width, height, vic }
    }
}
