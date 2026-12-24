//! The nodes of `data.json`, as `GenerateJsonForNode` of `HttpServer.cs` writes them.

use serde::{Deserialize, Deserializer};
use serde_json::value::RawValue;

/// A node: the computer, a piece of hardware, a quantity or a sensor.
#[derive(Deserialize)]
pub(super) struct Node {
    /// Name of the hardware or of the sensor. On the computer node it is the name of the
    /// PC, which is never kept.
    #[serde(rename = "Text", default)]
    pub(super) text: String,
    /// Version of the program, only on the root and only from 0.9.7.
    #[serde(rename = "Version")]
    pub(super) version: Option<String>,
    #[serde(rename = "HardwareId")]
    pub(super) hardware_id: Option<String>,
    #[serde(rename = "ImageURL", default)]
    pub(super) image: String,
    #[serde(rename = "SensorId")]
    pub(super) sensor_id: Option<String>,
    #[serde(rename = "Type")]
    pub(super) kind: Option<String>,
    /// The value and the maximum as the window shows them, with their unit.
    #[serde(rename = "Value", default)]
    pub(super) shown: String,
    #[serde(rename = "Max", default)]
    pub(super) shown_max: String,
    /// The `Raw*` fields are `None` only when the key is missing, not when it is null.
    #[serde(rename = "RawValue", default, deserialize_with = "present")]
    pub(super) value: Option<Box<RawValue>>,
    #[serde(rename = "RawMin", default, deserialize_with = "present")]
    pub(super) min: Option<Box<RawValue>>,
    #[serde(rename = "RawMax", default, deserialize_with = "present")]
    pub(super) max: Option<Box<RawValue>>,
    #[serde(rename = "Children", default)]
    pub(super) children: Vec<Node>,
}

fn present<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Box<RawValue>>, D::Error> {
    Box::<RawValue>::deserialize(from).map(Some)
}
