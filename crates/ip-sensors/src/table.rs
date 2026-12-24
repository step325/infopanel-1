//! The table a plugin publishes (`IPluginTable`, read by `TableSensorDisplayItem`).

use std::sync::Arc;

use crate::Numbers;

/// A plugin table, with its numbers not yet turned into text.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Table {
    /// Column names, in order; they make the header row.
    pub columns: Vec<Arc<str>>,
    /// Rows of cells, in the order of the columns. A missing cell is empty.
    pub rows: Vec<Vec<Cell>>,
    /// `DefaultFormat` (`column:width|...`), which a new table element takes.
    pub default_format: Arc<str>,
}

/// One cell of a [`Table`].
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// A text, shown as it is.
    Text(Arc<str>),
    /// A measurement.
    Number {
        /// Its values.
        numbers: Numbers,
        /// Unit as given by the plugin.
        unit: Arc<str>,
    },
}

impl Table {
    /// `ToString()` of the C# table, which is its text as a sensor: the cells of the first
    /// row joined by `", "`, or `-` without rows.
    ///
    /// `number` turns a measurement into text, which is not done here. C# writes one
    /// decimal followed by the unit, and `100%` or `0%` (`ProxyPluginSensor.ToString`).
    pub fn summary(&self, number: impl Fn(&Numbers, &str) -> String) -> String {
        let Some(row) = self.rows.first() else {
            return "-".to_owned();
        };
        let cell = |column| match row.get(column) {
            Some(Cell::Text(text)) => text.to_string(),
            Some(Cell::Number { numbers, unit }) => number(numbers, unit),
            None => String::new(),
        };
        let cells: Vec<String> = (0..self.columns.len()).map(cell).collect();
        cells.join(", ")
    }
}
