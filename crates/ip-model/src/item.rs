//! The display items of a profile.

mod base;
mod binding;
mod chart;
mod chart_items;
mod color;
mod donut;
pub(crate) mod enums;
mod gauge;
mod group;
mod guide;
mod identity;
mod image;
mod image_items;
mod layout;
pub(crate) mod normalize;
mod opaque;
mod other_name;
pub(crate) mod properties;
mod sensor;
mod shape;
pub(crate) mod slot;
mod slot_write;
mod style;
mod table;
mod text;

use crate::ItemError;
use crate::xml::{XmlContent, XmlElement};

pub use base::ItemBase;
pub use binding::SensorBinding;
pub use chart::ChartProperties;
pub use chart_items::{BarItem, GraphItem};
pub use donut::{DonutItem, ReadRadius};
pub use enums::{GradientType, GraphType, ImageType, SensorType, SensorValueType, ShapeType};
pub use gauge::{GaugeImage, GaugeItem};
pub use group::{GroupItem, ReadCount};
pub use guide::GuideItem;
pub use identity::ItemId;
pub use image::ImageProperties;
pub use image_items::{HttpImageItem, ImageItem, SensorImageItem};
pub use opaque::OpaqueItem;
pub use properties::Layout;
pub use sensor::SensorItem;
pub use shape::ShapeItem;
pub use style::TextStyle;
pub use table::TableSensorItem;
pub use text::{CalendarItem, ClockItem, TextItem};

const TAG: &str = "DisplayItem";
/// The attribute written for the type of an item.
const TYPE: &str = "xsi:type";

/// The typed items: each with its variant, its struct and the name of its C# class.
macro_rules! display_items {
    ($($variant:ident($item:ident) = $class:ident,)+) => {
        /// One item of a profile, by concrete type.
        #[derive(Debug, Clone, PartialEq)]
        pub enum DisplayItem {
            $(
                #[doc = concat!("`", stringify!($class), "`.")]
                $variant($item),
            )+
            /// Anything else, kept untouched.
            Opaque(OpaqueItem),
        }

        impl DisplayItem {
            /// The part common to every item; `None` for an opaque one.
            pub fn base(&self) -> Option<&ItemBase> {
                match self {
                    $(Self::$variant(item) => Some(&item.base),)+
                    Self::Opaque(_) => None,
                }
            }

            fn base_mut(&mut self) -> Option<&mut ItemBase> {
                match self {
                    $(Self::$variant(item) => Some(&mut item.base),)+
                    Self::Opaque(_) => None,
                }
            }

            pub(crate) fn from_element(element: &XmlElement) -> Self {
                let typed = match element.xsi_attribute("type").filter(|_| element.name() == TAG) {
                    $(Some(stringify!($class)) => properties::read(element).map(Self::$variant),)+
                    _ => return Self::opaque(element, None),
                };
                typed.unwrap_or_else(|problem| Self::opaque(element, Some(problem)))
            }

            pub(crate) fn to_element(&self) -> XmlElement {
                let (class, children, layout) = match self {
                    $(Self::$variant(item) => {
                        (stringify!($class), properties::write(item), &item.layout)
                    })+
                    Self::Opaque(item) => return item.element.clone(),
                };
                let attributes = vec![(TYPE.to_owned(), class.to_owned())];
                XmlElement::new(TAG, attributes, XmlContent::Elements(children))
                    .with_attributes(layout.attributes())
            }
        }
    };
}

display_items! {
    Text(TextItem) = TextDisplayItem,
    Sensor(SensorItem) = SensorDisplayItem,
    Clock(ClockItem) = ClockDisplayItem,
    Calendar(CalendarItem) = CalendarDisplayItem,
    TableSensor(TableSensorItem) = TableSensorDisplayItem,
    Image(ImageItem) = ImageDisplayItem,
    HttpImage(HttpImageItem) = HttpImageDisplayItem,
    SensorImage(SensorImageItem) = SensorImageDisplayItem,
    Gauge(GaugeItem) = GaugeDisplayItem,
    Graph(GraphItem) = GraphDisplayItem,
    Bar(BarItem) = BarDisplayItem,
    Donut(DonutItem) = DonutDisplayItem,
    Shape(ShapeItem) = ShapeDisplayItem,
    Guide(GuideItem) = GuideDisplayItem,
    Group(GroupItem) = GroupDisplayItem,
}

impl DisplayItem {
    /// The text style of the items of the text family; `None` for the others.
    pub fn style_mut(&mut self) -> Option<&mut TextStyle> {
        match self {
            Self::Text(item) => Some(&mut item.style),
            Self::Sensor(item) => Some(&mut item.style),
            Self::Clock(item) => Some(&mut item.style),
            Self::Calendar(item) => Some(&mut item.style),
            Self::TableSensor(item) => Some(&mut item.style),
            _ => None,
        }
    }

    fn opaque(element: &XmlElement, problem: Option<ItemError>) -> Self {
        Self::Opaque(OpaqueItem {
            element: element.clone(),
            problem,
        })
    }
}
