//! Elements, profiles and settings of InfoPanel, with XML reading and writing that the
//! C# program accepts. So far: the XML layer and the list of display items of a profile,
//! with the text family, the images and the gauge typed and every other item kept as it
//! is.
//!
//! Reading is tolerant, writing is faithful: a file written by .NET, read and written
//! back untouched, comes out byte for byte the same.

mod document;
mod error;
mod item;
mod xml;

pub use document::{DisplayItems, FileFormat, Newline, read_display_items, write_display_items};
pub use error::{ItemError, ModelError};
pub use item::{
    CalendarItem, ClockItem, DisplayItem, GaugeImage, GaugeItem, HttpImageItem, ImageItem,
    ImageProperties, ImageType, ItemBase, Layout, OpaqueItem, SensorBinding, SensorImageItem,
    SensorItem, SensorType, SensorValueType, TableSensorItem, TextItem, TextStyle,
};
pub use xml::{XmlContent, XmlElement};
