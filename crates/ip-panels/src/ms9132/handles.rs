//! What the application keeps of a driver: the screen switch and who answered.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The `ScreenSwitch` of a VMAX, changeable while it runs. It takes effect
/// after the next picture.
#[derive(Debug, Clone)]
pub struct ScreenSwitch(Arc<AtomicBool>);

impl Default for ScreenSwitch {
    /// On, as in the settings of the C#.
    fn default() -> Self {
        Self(Arc::new(AtomicBool::new(true)))
    }
}

impl ScreenSwitch {
    /// Turns the screen on or off.
    pub fn set(&self, on: bool) {
        self.0.store(on, Ordering::Relaxed);
    }

    /// The state asked for.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// What a bridge and its panel said at the last opening.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ms9132Identity {
    /// USB serial number.
    pub serial: Option<String>,
    /// Panel name of the EDID, shown beside the model.
    pub name: Option<String>,
    /// Width of the mode set.
    pub width: u32,
    /// Height of the mode set.
    pub height: u32,
    /// Register 00 32 of the DS339; only a warning in the C#.
    pub connected: Option<bool>,
}
