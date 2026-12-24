//! The refresh interval of an image, which the Linux port calls
//! `RefreshIntervalSeconds`, and the items of a gauge or of an image that change.
mod common;

use common::{frame, load, parse, saved_as, text_of};
use ip_model::{DisplayItem, DisplayItems, GaugeImage};

const WINDOWS: &str = "<RefreshInterval>30</RefreshInterval>";
const LINUX: &str = "<RefreshIntervalSeconds>30</RefreshIntervalSeconds>";

/// A file of the oracle with the Linux name (deduced from the Linux sources: same
/// place, same values).
fn linux(file: &str) -> (String, DisplayItems) {
    let source = text_of(file).replace(WINDOWS, LINUX);
    assert!(source.contains(LINUX), "{file}");
    let list = parse(&source);
    (source, list)
}

fn written(list: &DisplayItems) -> String {
    saved_as(list.items.clone(), list.format.clone())
}

#[test]
fn an_untouched_item_keeps_the_linux_name() {
    for file in [
        "oracle/image_custom.xml",
        "oracle/http_custom.xml",
        "oracle/sensor_image_custom.xml",
        "oracle/gauge_custom.xml",
    ] {
        let (source, list) = linux(file);
        assert_eq!(written(&list), source, "{file}");
    }
}

#[test]
fn a_changed_item_takes_the_windows_name() {
    let (source, mut list) = linux("oracle/image_custom.xml");
    let Some(DisplayItem::Image(image)) = list.items.first_mut() else {
        panic!("{:?}", list.items);
    };
    assert_eq!(image.image.refresh_interval, 30);
    image.base.x = 5;
    let expected = source
        .replace(LINUX, WINDOWS)
        .replace("<X>-7</X>", "<X>5</X>");
    assert_eq!(written(&list), expected);
}

#[test]
fn a_changed_image_of_a_gauge_takes_the_windows_name() {
    let (source, mut list) = linux("oracle/gauge_custom.xml");
    let Some(DisplayItem::Gauge(gauge)) = list.items.first_mut() else {
        panic!("{:?}", list.items);
    };
    let Some(GaugeImage::Image(image)) = gauge.images.first_mut() else {
        panic!("{:?}", gauge.images);
    };
    image.image.refresh_interval = 60;
    let expected = source.replacen(LINUX, "<RefreshInterval>60</RefreshInterval>", 1);
    assert_eq!(written(&list), expected);
}

/// Deduced: .NET writes no element for a text that is null.
#[test]
fn a_removed_text_is_not_written() {
    let mut list = load("oracle/image_custom.xml");
    let Some(DisplayItem::Image(image)) = list.items.first_mut() else {
        panic!("{:?}", list.items);
    };
    image.image.file_path = None;
    assert!(!written(&list).contains("FilePath"));
}

/// Deduced: an image added to the empty list of the Linux sample goes into `Images`,
/// and nothing else of the gauge changes.
#[test]
fn an_image_added_to_a_gauge_goes_into_its_list() {
    let mut list = load("displayitems.xml");
    let Some(DisplayItem::Gauge(gauge)) = list.items.get_mut(2) else {
        panic!("{:?}", list.items);
    };
    gauge.images.push(GaugeImage::Image(frame("0.png")));
    let text = written(&list);
    let images = text.split_once("<Images>").map_or("", |(_, rest)| rest);
    assert!(images.contains("<FilePath>0.png</FilePath>"), "{text}");
    assert!(!text.contains("AnimationSpeed"), "{text}");
}
