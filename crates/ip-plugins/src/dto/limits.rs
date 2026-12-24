//! The number to send for what the user typed, as the settings page of the original makes
//! it (`PluginsViewModel.cs:323-345`).

use super::{ConfigProperty, ConfigType};
use crate::ConfigValue;

impl ConfigProperty {
    /// The value for `ApplyConfigAsync` of a `Double`, or of an `Integer`: rounded to even,
    /// then kept inside the limits. When the limits are the wrong way round, where the
    /// original throws, the upper one wins.
    pub fn number(&self, input: f64) -> ConfigValue {
        let whole = self.kind == ConfigType::Integer;
        let (mut value, low, high) = if whole {
            let low = self.min_value.map(f64::ceil);
            let high = self.max_value.map(f64::floor);
            (input.round_ties_even(), low, high)
        } else {
            (input, self.min_value, self.max_value)
        };
        if let Some(low) = low
            && value < low
        {
            value = low;
        }
        if let Some(high) = high
            && value > high
        {
            value = high;
        }
        if whole {
            // Saturates at the ends of the 32 bits of the host's `int`.
            ConfigValue::Integer(value as i32)
        } else {
            ConfigValue::Double(value)
        }
    }
}
