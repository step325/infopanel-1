//! A new item of each type is written as .NET writes it, property by property.
mod common;

use common::{arial, forget, load, saved, text_of};
use ip_model::{
    CalendarItem, ClockItem, DisplayItem, GaugeItem, HttpImageItem, ImageItem, SensorImageItem,
    SensorItem, TableSensorItem, TextItem,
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
