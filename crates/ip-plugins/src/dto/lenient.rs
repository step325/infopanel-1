//! What Newtonsoft writes that plain serde does not read.

use serde::de::{Deserialize, DeserializeOwned, Deserializer, Error};
use serde_json::value::RawValue;
use std::str::FromStr;

/// An explicit `null` as the default value.
pub(super) fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// A JSON number, or the text Newtonsoft writes for one that is not finite. The number is
/// parsed straight to `T`, so that an `f32` is rounded only once.
fn parse<T: DeserializeOwned + FromStr>(raw: &str) -> Option<T> {
    match raw
        .strip_prefix('"')
        .and_then(|text| text.strip_suffix('"'))
    {
        Some(special @ ("NaN" | "Infinity" | "-Infinity")) => special.parse().ok(),
        Some(_) => None,
        None => serde_json::from_str(raw).ok(),
    }
}

/// A `float` or `double` of the host.
pub(super) fn number<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + FromStr,
{
    let raw = Box::<RawValue>::deserialize(deserializer)?;
    parse(raw.get()).ok_or_else(|| D::Error::custom(format!("not a number: {}", raw.get())))
}

/// A `double?` of the host.
pub(super) fn optional_number<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let Some(raw) = Option::<Box<RawValue>>::deserialize(deserializer)? else {
        return Ok(None);
    };
    let value = parse(raw.get());
    value
        .map(Some)
        .ok_or_else(|| D::Error::custom(format!("not a number: {}", raw.get())))
}

/// A `string[]?` whose elements may be null.
pub(super) fn optional_texts<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    let texts = Option::<Vec<Option<String>>>::deserialize(deserializer)?;
    Ok(texts.map(|all| all.into_iter().map(Option::unwrap_or_default).collect()))
}
