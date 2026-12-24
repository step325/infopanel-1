//! The display items of a profile.

mod base;
mod binding;
mod color;
mod enums;
mod gauge;
mod image;
mod image_items;
mod other_name;
mod properties;
mod sensor;
mod slot;
mod style;
mod table;
mod text;

use crate::ItemError;
use crate::xml::{XmlContent, XmlElement};

pub use base::ItemBase;
pub use binding::SensorBinding;
pub use enums::{ImageType, SensorType, SensorValueType};
pub use gauge::{GaugeImage, GaugeItem};
pub use image::ImageProperties;
pub use image_items::{HttpImageItem, ImageItem, SensorImageItem};
pub use properties::Layout;
pub use sensor::SensorItem;
pub use style::TextStyle;
pub use table::TableSensorItem;
pub use text::{CalendarItem, ClockItem, TextItem};

const TAG: &str = "DisplayItem";
const TYPE: &str = "xsi:type";

/// An element the model has no type for, or could not understand: written back as read.
#[derive(Debug, Clone, PartialEq)]
pub struct OpaqueItem {
    element: XmlElement,
    problem: Option<ItemError>,
}

impl OpaqueItem {
    /// The .NET class name the element declares.
    pub fn type_name(&self) -> Option<&str> {
        self.element.attribute(TYPE)
    }

    /// Why an item of a type the model knows could not be read.
    pub fn problem(&self) -> Option<&ItemError> {
        self.problem.as_ref()
    }

    /// The element as read.
    pub fn element(&self) -> &XmlElement {
        &self.element
    }
}

/// One item of a profile, by concrete type.
#[derive(Debug, Clone, PartialEq)]
pub enum DisplayItem {
    /// `TextDisplayItem`.
    Text(TextItem),
    /// `SensorDisplayItem`.
    Sensor(SensorItem),
    /// `ClockDisplayItem`.
    Clock(ClockItem),
    /// `CalendarDisplayItem`.
    Calendar(CalendarItem),
    /// `TableSensorDisplayItem`.
    TableSensor(TableSensorItem),
    /// `ImageDisplayItem`.
    Image(ImageItem),
    /// `HttpImageDisplayItem`.
    HttpImage(HttpImageItem),
    /// `SensorImageDisplayItem`.
    SensorImage(SensorImageItem),
    /// `GaugeDisplayItem`.
    Gauge(GaugeItem),
    /// Anything else, kept untouched.
    Opaque(OpaqueItem),
}

impl DisplayItem {
    /// The part common to every item; `None` for an opaque one.
    pub fn base(&self) -> Option<&ItemBase> {
        match self {
            Self::Text(item) => Some(&item.base),
            Self::Sensor(item) => Some(&item.base),
            Self::Clock(item) => Some(&item.base),
            Self::Calendar(item) => Some(&item.base),
            Self::TableSensor(item) => Some(&item.base),
            Self::Image(item) => Some(&item.base),
            Self::HttpImage(item) => Some(&item.base),
            Self::SensorImage(item) => Some(&item.base),
            Self::Gauge(item) => Some(&item.base),
            Self::Opaque(_) => None,
        }
    }

    /// The text style of the items of the text family; `None` for the others.
    pub fn style_mut(&mut self) -> Option<&mut TextStyle> {
        match self {
            Self::Text(item) => Some(&mut item.style),
            Self::Sensor(item) => Some(&mut item.style),
            Self::Clock(item) => Some(&mut item.style),
            Self::Calendar(item) => Some(&mut item.style),
            Self::TableSensor(item) => Some(&mut item.style),
            Self::Image(_) | Self::HttpImage(_) | Self::SensorImage(_) | Self::Gauge(_) => None,
            Self::Opaque(_) => None,
        }
    }

    pub(crate) fn from_element(element: &XmlElement) -> Self {
        let typed = match element.attribute(TYPE).filter(|_| element.name() == TAG) {
            Some("TextDisplayItem") => properties::read(element).map(Self::Text),
            Some("SensorDisplayItem") => properties::read(element).map(Self::Sensor),
            Some("ClockDisplayItem") => properties::read(element).map(Self::Clock),
            Some("CalendarDisplayItem") => properties::read(element).map(Self::Calendar),
            Some("TableSensorDisplayItem") => properties::read(element).map(Self::TableSensor),
            Some("ImageDisplayItem") => properties::read(element).map(Self::Image),
            Some("HttpImageDisplayItem") => properties::read(element).map(Self::HttpImage),
            Some("SensorImageDisplayItem") => properties::read(element).map(Self::SensorImage),
            Some("GaugeDisplayItem") => properties::read(element).map(Self::Gauge),
            _ => return Self::opaque(element, None),
        };
        typed.unwrap_or_else(|problem| Self::opaque(element, Some(problem)))
    }

    pub(crate) fn to_element(&self) -> XmlElement {
        let (kind, children) = match self {
            Self::Text(item) => ("TextDisplayItem", properties::write(item)),
            Self::Sensor(item) => ("SensorDisplayItem", properties::write(item)),
            Self::Clock(item) => ("ClockDisplayItem", properties::write(item)),
            Self::Calendar(item) => ("CalendarDisplayItem", properties::write(item)),
            Self::TableSensor(item) => ("TableSensorDisplayItem", properties::write(item)),
            Self::Image(item) => ("ImageDisplayItem", properties::write(item)),
            Self::HttpImage(item) => ("HttpImageDisplayItem", properties::write(item)),
            Self::SensorImage(item) => ("SensorImageDisplayItem", properties::write(item)),
            Self::Gauge(item) => ("GaugeDisplayItem", properties::write(item)),
            Self::Opaque(item) => return item.element.clone(),
        };
        let attributes = vec![(TYPE.to_owned(), kind.to_owned())];
        XmlElement::new(TAG, attributes, XmlContent::Elements(children))
    }

    fn opaque(element: &XmlElement, problem: Option<ItemError>) -> Self {
        Self::Opaque(OpaqueItem {
            element: element.clone(),
            problem,
        })
    }
}
