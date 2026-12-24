//! A value read from a sensor.

use std::sync::Arc;

use crate::Table;

/// Latest state of one sensor. Turning it into text is not done here.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// Original name (`SensorName` in the profiles).
    pub name: Arc<str>,
    /// Quantity measured, named as the source names it (for example `Temperature`).
    pub kind: Arc<str>,
    /// Unit as given by the source; empty for text and tables.
    pub unit: Arc<str>,
    /// The value itself.
    pub value: Value,
}

/// What a sensor holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A measurement.
    Number(Numbers),
    /// A text published by a plugin.
    Text(Arc<str>),
    /// A table published by a plugin.
    Table(Arc<Table>),
}

/// The numbers of a measurement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Numbers {
    /// Current value.
    pub now: f64,
    /// Lowest value seen by the source.
    pub min: f64,
    /// Highest value seen by the source.
    pub max: f64,
    /// Average, when the source has one (LibreHardwareMonitor has none; C# shows 0).
    pub average: Option<f64>,
}

impl Reading {
    /// Current value of a measurement; `None` for text and tables.
    pub fn now(&self) -> Option<f64> {
        match &self.value {
            Value::Number(numbers) => Some(numbers.now),
            Value::Text(_) | Value::Table(_) => None,
        }
    }
}
