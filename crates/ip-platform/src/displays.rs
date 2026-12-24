//! The monitors connected now.

use crate::{Monitor, PlatformError};

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// The monitors, in the order the system lists them, which [`crate::choose`] relies on.
/// Asked anew at each call. [`crate::prepare_process`] must have run for the sizes to be
/// physical pixels.
pub fn monitors() -> Result<Vec<Monitor>, PlatformError> {
    #[cfg(windows)]
    {
        let mut found = windows::enumerate()?;
        crate::apply_friendly_names(&mut found, &windows::names::declared());
        Ok(found)
    }
    #[cfg(not(windows))]
    {
        Err(PlatformError::Unsupported("listing the monitors"))
    }
}
