//! The DTOs of `InfoPanel.Plugins.Ipc/Dtos.cs`. The host omits the fields that are null and
//! ignores nothing else, so every field has the default of the C# class.

mod data;
mod lenient;
mod limits;
mod metadata;
mod updates;

pub use data::{Container, Entry, Kind, SensorValue, TableCell, TableValue};
pub use metadata::{ConfigProperty, ConfigType, ImageDescriptor, PluginAction, PluginMetadata};
pub use updates::{EntryUpdate, Performance, SensorBatch};
