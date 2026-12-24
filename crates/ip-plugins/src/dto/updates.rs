//! What the host sends while it runs.

use serde::Deserialize;

use super::lenient::{null_default, number};
use super::{Kind, SensorValue, TableValue};

/// `SensorUpdateBatchDto`: the changed entries of one plugin.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct SensorBatch {
    /// The plugin.
    #[serde(deserialize_with = "null_default")]
    pub plugin_id: String,
    /// Its changed entries.
    #[serde(deserialize_with = "null_default")]
    pub updates: Vec<EntryUpdate>,
}

/// `EntryUpdateDto`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct EntryUpdate {
    /// Container of the entry.
    #[serde(deserialize_with = "null_default")]
    pub container_id: String,
    /// The entry.
    #[serde(deserialize_with = "null_default")]
    pub entry_id: String,
    /// Which value is set.
    #[serde(rename = "Type")]
    pub kind: Kind,
    /// Value of a sensor.
    pub sensor_value: Option<SensorValue>,
    /// Value of a text; missing at every round while the plugin holds a null string.
    pub text_value: Option<String>,
    /// Value of a table, always whole.
    pub table_value: Option<TableValue>,
}

/// `PluginPerformanceDto`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Performance {
    /// The plugin.
    #[serde(deserialize_with = "null_default")]
    pub plugin_id: String,
    /// Duration of its last update.
    pub update_time_milliseconds: i64,
    /// Processor use of the whole host process.
    #[serde(deserialize_with = "number")]
    pub cpu_percent: f64,
}
