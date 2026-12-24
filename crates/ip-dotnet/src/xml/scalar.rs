use super::trim;
use crate::XmlValueError;

/// Writes a `bool`.
pub fn write_bool(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

/// Reads a `bool`: `true`, `false`, `1` or `0`, in lower case only.
pub fn parse_bool(text: &str) -> Result<bool, XmlValueError> {
    match trim(text) {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ => Err(XmlValueError::new("bool", text)),
    }
}

/// Reads an integer; .NET allows a sign on signed types only, not even `-0` or `+1`
/// on the unsigned ones.
fn integer<T: TryFrom<i128>>(
    text: &str,
    kind: &'static str,
    signed: bool,
) -> Result<T, XmlValueError> {
    let body = trim(text);
    let has_sign = body.starts_with(['+', '-']);
    let value = body.parse::<i128>().ok().filter(|_| signed || !has_sign);
    value
        .and_then(|v| T::try_from(v).ok())
        .ok_or_else(|| XmlValueError::new(kind, text))
}

/// Reads an `int`.
pub fn parse_i32(text: &str) -> Result<i32, XmlValueError> {
    integer(text, "int", true)
}

/// Reads a `long`.
pub fn parse_i64(text: &str) -> Result<i64, XmlValueError> {
    integer(text, "long", true)
}

/// Reads a `uint`.
pub fn parse_u32(text: &str) -> Result<u32, XmlValueError> {
    integer(text, "uint", false)
}

/// Reads a `byte`.
pub fn parse_u8(text: &str) -> Result<u8, XmlValueError> {
    integer(text, "byte", false)
}
