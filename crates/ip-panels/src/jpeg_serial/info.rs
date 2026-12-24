//! The JSON of `getDeviceInfo` (`JLD:190-207`), read with the rules of
//! `System.Text.Json`: names without case, integers only as numbers. Only what
//! is used has to be of its type (analysis §3.5).

use serde_json::{Map, Value};

/// The reply of a Jungle Leopard panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JlInfo {
    /// 200 when all is well; 0 when absent.
    pub status: i32,
    /// Native width; 0 when absent.
    pub width: i32,
    /// Native height; 0 when absent.
    pub height: i32,
    /// Model.
    pub model: Option<String>,
    /// Unique identifier.
    pub uid: Option<String>,
    /// Firmware version.
    pub version: Option<String>,
}

fn field<'a>(object: &'a Map<String, Value>, name: &str) -> Option<&'a Value> {
    let mut named = object
        .iter()
        .filter(|(key, _)| key.eq_ignore_ascii_case(name));
    named.next_back().map(|(_, value)| value)
}

/// Zero when absent; none when it is not an integer.
fn integer(object: &Map<String, Value>, name: &str) -> Option<i32> {
    match field(object, name) {
        None => Some(0),
        Some(value) => i32::try_from(value.as_i64()?).ok(),
    }
}

fn text(object: &Map<String, Value>, name: &str) -> Option<String> {
    Some(field(object, name)?.as_str()?.to_owned())
}

/// Reads the payload of the reply; none if it is not the JSON expected.
#[must_use]
pub fn parse_jl_info(payload: &[u8]) -> Option<JlInfo> {
    // A shorter reply is an error byte.
    if payload.len() < 5 {
        return None;
    }
    let json = String::from_utf8_lossy(payload);
    let value: Value = serde_json::from_str(json.trim_matches('\0')).ok()?;
    let object = value.as_object()?;
    Some(JlInfo {
        status: integer(object, "status")?,
        width: integer(object, "width")?,
        height: integer(object, "height")?,
        model: text(object, "model"),
        uid: text(object, "uid"),
        version: text(object, "version"),
    })
}
