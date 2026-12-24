//! Containers, entries and their values.

use serde::Deserialize;

use super::lenient::{null_default, number};

/// The `Type` of an entry or of a table cell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(from = "Option<String>")]
pub enum Kind {
    /// `sensor`.
    Sensor,
    /// `text`.
    Text,
    /// `table`.
    Table,
    /// Anything else; the host leaves it empty for data of no known interface.
    #[default]
    Other,
}

impl From<Option<String>> for Kind {
    fn from(text: Option<String>) -> Self {
        match text.as_deref() {
            Some("sensor") => Self::Sensor,
            Some("text") => Self::Text,
            Some("table") => Self::Table,
            _ => Self::Other,
        }
    }
}

/// `ContainerDto`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Container {
    /// Id of the container.
    #[serde(deserialize_with = "null_default")]
    pub id: String,
    /// Name shown in the tree.
    #[serde(deserialize_with = "null_default")]
    pub name: String,
    /// Whether the container is left out of the ids saved in the profiles.
    pub is_ephemeral_path: bool,
    /// Its entries, in the order of the plugin.
    #[serde(deserialize_with = "null_default")]
    pub entries: Vec<Entry>,
}

/// `EntryDto`: which of the three values is set follows `kind`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct Entry {
    /// Id of the entry.
    #[serde(deserialize_with = "null_default")]
    pub id: String,
    /// Name shown in the tree.
    #[serde(deserialize_with = "null_default")]
    pub name: String,
    /// What the entry is.
    #[serde(rename = "Type")]
    pub kind: Kind,
    /// Value of a sensor.
    pub sensor_value: Option<SensorValue>,
    /// Value of a text; missing when the plugin holds a null string.
    pub text_value: Option<String>,
    /// Value of a table.
    pub table_value: Option<TableValue>,
}

/// `SensorValueDto`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct SensorValue {
    /// Current value.
    #[serde(deserialize_with = "number")]
    pub value: f32,
    /// Lowest value.
    #[serde(deserialize_with = "number")]
    pub value_min: f32,
    /// Highest value.
    #[serde(deserialize_with = "number")]
    pub value_max: f32,
    /// Average value.
    #[serde(deserialize_with = "number")]
    pub value_avg: f32,
    /// Unit, when the sensor has one.
    pub unit: Option<String>,
}

/// `TableValueDto`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct TableValue {
    /// Names of the columns.
    #[serde(deserialize_with = "null_default")]
    pub columns: Vec<String>,
    /// Cells, row by row.
    #[serde(deserialize_with = "null_default")]
    pub rows: Vec<Vec<TableCell>>,
    /// Columns and widths chosen by the plugin, as `0:200|1:60`.
    #[serde(deserialize_with = "null_default")]
    pub default_format: String,
}

/// `TableCellDto`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct TableCell {
    /// A sensor or a text.
    #[serde(rename = "Type")]
    pub kind: Kind,
    /// Value of a text cell.
    pub text_value: Option<String>,
    /// Value of a sensor cell.
    pub sensor_value: Option<SensorValue>,
    /// Name of a sensor cell.
    pub sensor_name: Option<String>,
    /// Unit of a sensor cell.
    pub sensor_unit: Option<String>,
}
