//! Elements, profiles and settings of InfoPanel, with XML reading and writing that the
//! C# program accepts. So far: the XML layer and the list of display items of a profile,
//! with every type of the Windows program; an unknown type is kept as it is.
//!
//! Reading is tolerant, writing is faithful: a file written by .NET, read and written
//! back untouched, comes out byte for byte the same. What the C# setters change while
//! reading is applied only on request, by [`DisplayItem::normalize`].

mod document;
mod error;
mod item;
mod xml;

pub use document::{DisplayItems, FileFormat, Newline, read_display_items, write_display_items};
pub use error::{ItemError, ModelError};
pub use item::{
    BarItem, CalendarItem, ChartProperties, ClockItem, DisplayItem, DonutItem, GaugeImage,
    GaugeItem, GradientType, GraphItem, GraphType, GroupItem, GuideItem, HttpImageItem, ImageItem,
    ImageProperties, ImageType, ItemBase, Layout, OpaqueItem, ReadRadius, SensorBinding,
    SensorImageItem, SensorItem, SensorType, SensorValueType, ShapeItem, ShapeType,
    TableSensorItem, TextItem, TextStyle,
};
pub use xml::{XmlContent, XmlElement};
