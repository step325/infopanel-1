//! The value given to `ApplyConfigAsync`.

use serde::{Serialize, Serializer};

/// A value with the JSON type the host expects for the setting. The host receives it as
/// `bool`, `long`, `double`, `string` or null and converts it with `Convert`, so a wrong
/// type silently becomes another value.
#[derive(Debug, Clone, PartialEq)]
pub enum ConfigValue {
    /// No value.
    Null,
    /// For a `Boolean`.
    Boolean(bool),
    /// For an `Integer`.
    Integer(i32),
    /// For a `Double`.
    Double(f64),
    /// For a `String` or a `Choice`.
    Text(String),
}

impl Serialize for ConfigValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Null => serializer.serialize_unit(),
            Self::Boolean(value) => serializer.serialize_bool(*value),
            Self::Integer(value) => serializer.serialize_i32(*value),
            // As Newtonsoft does; JSON has no such numbers.
            Self::Double(value) if value.is_nan() => serializer.serialize_str("NaN"),
            Self::Double(value) if value.is_infinite() && *value > 0.0 => {
                serializer.serialize_str("Infinity")
            }
            Self::Double(value) if value.is_infinite() => serializer.serialize_str("-Infinity"),
            Self::Double(value) => serializer.serialize_f64(*value),
            Self::Text(value) => serializer.serialize_str(value),
        }
    }
}
