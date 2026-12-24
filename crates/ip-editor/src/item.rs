//! What the editor needs from any item, whatever its class.

use ip_model::{DisplayItem, ItemBase};

/// The common part of an item, to change it; `None` for one that is kept as it is.
pub fn base_mut(item: &mut DisplayItem) -> Option<&mut ItemBase> {
    Some(match item {
        DisplayItem::Text(it) => &mut it.base,
        DisplayItem::Sensor(it) => &mut it.base,
        DisplayItem::Clock(it) => &mut it.base,
        DisplayItem::Calendar(it) => &mut it.base,
        DisplayItem::TableSensor(it) => &mut it.base,
        DisplayItem::Image(it) => &mut it.base,
        DisplayItem::HttpImage(it) => &mut it.base,
        DisplayItem::SensorImage(it) => &mut it.base,
        DisplayItem::Gauge(it) => &mut it.base,
        DisplayItem::Graph(it) => &mut it.base,
        DisplayItem::Bar(it) => &mut it.base,
        DisplayItem::Donut(it) => &mut it.base,
        DisplayItem::Shape(it) => &mut it.base,
        DisplayItem::Guide(it) => &mut it.base,
        DisplayItem::Group(it) => &mut it.base,
        DisplayItem::Opaque(_) => return None,
    })
}

/// The type as the list shows it and searches it (`DisplayItem.Kind`); empty for an
/// item that is kept as it is.
pub fn kind(item: &DisplayItem) -> &'static str {
    match item {
        DisplayItem::Text(_) => "Text",
        DisplayItem::Sensor(_) => "Sensor",
        DisplayItem::Clock(_) => "Clock",
        DisplayItem::Calendar(_) => "Calendar",
        DisplayItem::TableSensor(_) => "Table",
        DisplayItem::Image(_) => "Image",
        DisplayItem::HttpImage(_) => "Http Image",
        DisplayItem::SensorImage(_) => "Sensor Image",
        DisplayItem::Gauge(_) => "Gauge",
        DisplayItem::Graph(_) => "Graph",
        DisplayItem::Bar(_) => "Bar",
        DisplayItem::Donut(_) => "Donut",
        DisplayItem::Shape(_) => "Shape",
        DisplayItem::Guide(_) => "Guide",
        DisplayItem::Group(_) => "Group",
        DisplayItem::Opaque(_) => "",
    }
}

/// Whether two values are the same. A NaN read from a file is not equal to itself, and
/// would count as a change every time it is compared.
pub fn same_value<T: PartialEq + std::fmt::Debug>(one: &T, other: &T) -> bool {
    one == other || format!("{one:?}") == format!("{other:?}")
}
