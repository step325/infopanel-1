//! What a panel said of itself at its last opening.

use std::sync::{Arc, Mutex, PoisonError};

use super::ThermalrightModel;

/// Who answered: what the C# saves and shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// The model, to be saved in the settings.
    pub model: &'static ThermalrightModel,
    /// Serial number of the answer, in hexadecimal.
    pub serial_number: Option<String>,
    /// The bytes of a ChiZhu answer, as shown to the user.
    pub details: Option<String>,
}

/// Where a driver leaves the identity of its panel. The application keeps a
/// clone and reads it once the panel is open.
#[derive(Debug, Clone, Default)]
pub struct IdentitySlot(Arc<Mutex<Option<Identity>>>);

impl IdentitySlot {
    /// The identity of the last opening; none before the first.
    #[must_use]
    pub fn get(&self) -> Option<Identity> {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.clone()
    }

    pub(super) fn set(&self, identity: Identity) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(identity);
    }
}

/// `BitConverter.ToString` without its dashes.
pub(super) fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02X}")).collect()
}
