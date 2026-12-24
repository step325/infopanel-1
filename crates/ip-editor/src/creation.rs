//! New items, with the values the Windows program gives them when a button creates
//! them (`CommonActions.xaml.cs`, `SensorActions.xaml.cs`, `PluginSensors.xaml.cs`).

mod plain;
mod shown;

use ip_model::{DisplayItem, Profile};

use crate::EditorError;
use crate::sensor::SensorPick;

/// How a new item shows its sensor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorShape {
    /// The value written as text.
    Value,
    /// A line graph.
    Graph,
    /// A bar.
    Bar,
    /// A donut.
    Donut,
    /// A gauge made of images.
    Gauge,
    /// An image shown within two values.
    Image,
    /// A web image whose address the sensor gives; plugins only.
    HttpImage,
    /// A table; plugins only.
    Table,
}

/// An item a button can add.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NewItem {
    /// A fixed text.
    Text,
    /// A picture.
    Image,
    /// The time.
    Clock,
    /// The date.
    Calendar,
    /// A shape.
    Shape,
    /// An empty group.
    Group,
    /// A guide across the middle of the canvas.
    Guide,
    /// The name of a hardware node of the LibreHardwareMonitor tree, as text.
    HardwareName(String),
    /// A sensor.
    Sensor(SensorShape, SensorPick),
}

impl NewItem {
    /// The item, for a canvas and with the text defaults of this profile.
    pub fn build(&self, profile: &Profile) -> Result<DisplayItem, EditorError> {
        match self {
            Self::Sensor(shape, pick) => shown::build(*shape, pick, profile),
            other => Ok(plain::build(other, profile)),
        }
    }
}
