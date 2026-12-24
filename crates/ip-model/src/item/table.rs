//! A table provided by a plugin sensor.

use super::properties::{Layout, Properties};
use super::slot::Slot;
use super::{ItemBase, SensorType, SensorValueType, TextStyle};

/// A table of a plugin (`TableSensorDisplayItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct TableSensorItem {
    /// Common properties.
    pub base: ItemBase,
    /// Text properties.
    pub style: TextStyle,
    /// Written twice, as `_valueType` and `ValueType`.
    pub value_type: SensorValueType,
    /// Name of the sensor.
    pub sensor_name: String,
    /// Source of the sensor.
    pub sensor_type: SensorType,
    /// Plugin sensor identifier.
    pub plugin_sensor_id: String,
    /// Rows the table is sized for.
    pub max_rows: i32,
    /// Draws the column names.
    pub show_header: bool,
    /// Shown columns and widths: `column:width` entries separated by `|`.
    pub table_format: String,
    /// The elements of the file it came from.
    pub layout: Layout,
}

impl Default for TableSensorItem {
    fn default() -> Self {
        Self {
            base: ItemBase::default(),
            style: TextStyle::default(),
            value_type: SensorValueType::Now,
            sensor_name: String::new(),
            sensor_type: SensorType::Plugin,
            plugin_sensor_id: String::new(),
            max_rows: 10,
            show_header: true,
            table_format: "0:10|1:10|2:10|3:10|4:10|5:10".to_owned(),
            layout: Layout::default(),
        }
    }
}

impl TableSensorItem {
    const OWN: &'static [&'static str] = &[
        "_valueType",
        "SensorName",
        "SensorType",
        "ValueType",
        "PluginSensorId",
        "MaxRows",
        "ShowHeader",
        "TableFormat",
    ];
}

impl Properties for TableSensorItem {
    const NAMES: &'static [&'static [&'static str]] =
        &[ItemBase::NAMES, TextStyle::NAMES, Self::OWN];

    fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "_valueType" | "ValueType" => Slot::ValueType(&mut self.value_type),
            "SensorName" => Slot::Text(&mut self.sensor_name),
            "SensorType" => Slot::SensorType(&mut self.sensor_type),
            "PluginSensorId" => Slot::Text(&mut self.plugin_sensor_id),
            "MaxRows" => Slot::Int(&mut self.max_rows),
            "ShowHeader" => Slot::Bool(&mut self.show_header),
            "TableFormat" => Slot::Text(&mut self.table_format),
            _ => return self.base.slot(name).or_else(|| self.style.slot(name)),
        })
    }

    fn layout(&mut self) -> &mut Layout {
        &mut self.layout
    }
}
