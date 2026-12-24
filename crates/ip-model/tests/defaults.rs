//! A new item of each type is written as .NET writes it, property by property.
mod common;

use common::{arial, forget, load, saved, text_of};
use ip_model::{
    BarItem, CalendarItem, ClockItem, DisplayItem, DonutItem, GaugeItem, GraphItem, GroupItem,
    GuideItem, HttpImageItem, ImageItem, ItemBase, ItemId, SensorImageItem, SensorItem, ShapeItem,
    TableSensorItem, TextItem,
};

/// Observed: names, order and default of every property, against the oracle.
fn check(file: &str, item: DisplayItem) {
    assert_eq!(saved(vec![item.clone()]), text_of(file), "{file}");
    let read: Vec<DisplayItem> = load(file).items.into_iter().map(forget).collect();
    assert_eq!(read, vec![item], "{file}");
}

#[test]
fn text() {
    let item = TextItem {
        style: arial(),
        ..TextItem::default()
    };
    check("oracle/text_default.xml", DisplayItem::Text(item));
}

#[test]
fn sensor() {
    let item = SensorItem {
        style: arial(),
        ..SensorItem::default()
    };
    check("oracle/sensor_default.xml", DisplayItem::Sensor(item));
}

#[test]
fn clock() {
    let item = ClockItem {
        style: arial(),
        ..ClockItem::default()
    };
    check("oracle/clock_default.xml", DisplayItem::Clock(item));
}

#[test]
fn calendar() {
    let item = CalendarItem {
        style: arial(),
        ..CalendarItem::default()
    };
    check("oracle/calendar_default.xml", DisplayItem::Calendar(item));
}

#[test]
fn table_sensor() {
    let item = TableSensorItem {
        style: arial(),
        ..TableSensorItem::default()
    };
    check("oracle/table_default.xml", DisplayItem::TableSensor(item));
}

#[test]
fn image() {
    let item = DisplayItem::Image(ImageItem::default());
    check("oracle/image_default.xml", item);
}

/// Observed: `Type` is `URL` and `ReadOnly` `true`, and there is no `HttpUrl` without a
/// sensor.
#[test]
fn http_image() {
    let item = DisplayItem::HttpImage(HttpImageItem::default());
    check("oracle/http_default.xml", item);
}

#[test]
fn sensor_image() {
    let item = DisplayItem::SensorImage(SensorImageItem::default());
    check("oracle/sensor_image_default.xml", item);
}

#[test]
fn gauge() {
    let item = DisplayItem::Gauge(GaugeItem::default());
    check("oracle/gauge_default.xml", item);
}

/// Observed: the three charts, with both thresholds empty. A new donut is not square.
#[test]
fn charts() {
    let graph = DisplayItem::Graph(GraphItem::default());
    check("oracle/graph_default.xml", graph);
    let bar = DisplayItem::Bar(BarItem::default());
    check("oracle/bar_default.xml", bar);
    let donut = DisplayItem::Donut(DonutItem::default());
    check("oracle/donut_default.xml", donut);
}

#[test]
fn shape_guide_and_group() {
    let shape = DisplayItem::Shape(ShapeItem::default());
    check("oracle/shape_default.xml", shape);
    let guide = DisplayItem::Guide(GuideItem::default());
    check("oracle/guide_default.xml", guide);
    let group = DisplayItem::Group(GroupItem::default());
    check("oracle/group_default.xml", group);
}

/// The `Guid` of `DisplayItem`, which `XmlIgnore` keeps out of the file.
#[test]
fn each_item_has_an_identity_which_a_copy_keeps_and_equality_ignores() {
    let (first, second) = (ItemBase::default(), ItemBase::default());
    assert_ne!(first.id, second.id);
    assert_eq!(first, second);
    assert_eq!(first.clone().id, first.id);
}

/// Next to the test above, which is about the plain copy: the second item of a
/// duplication, as each `Clone` of the C# that gives a new `Guid`.
#[test]
fn a_duplicate_has_identities_of_its_own_the_items_of_groups_included() {
    let inner = DisplayItem::Group(GroupItem {
        items: vec![DisplayItem::Bar(BarItem::default())],
        ..GroupItem::default()
    });
    let group = DisplayItem::Group(GroupItem {
        items: vec![inner, DisplayItem::Graph(GraphItem::default())],
        ..GroupItem::default()
    });
    let copy = group.duplicate();
    assert_eq!(copy, group);
    let (before, after) = (identities(&group), identities(&copy));
    assert_eq!(before.len(), 4);
    assert!(after.iter().all(|id| !before.contains(id)), "{after:?}");
}

/// The identities of an item and of everything inside it.
fn identities(item: &DisplayItem) -> Vec<ItemId> {
    let mut found: Vec<ItemId> = item.base().map(|base| base.id).into_iter().collect();
    if let DisplayItem::Group(group) = item {
        found.extend(group.items.iter().flat_map(identities));
    }
    found
}
