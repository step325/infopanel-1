//! The effects of the C# setters, applied on request by `normalize`: the nearest tests
//! are those of `reading.rs`, which is full.
mod common;

use common::{assert_kept, assert_read_like_dotnet, case_items, forget, load, parse, text_of};
use ip_model::{
    DisplayItem, DisplayItems, DonutItem, GaugeImage, GaugeItem, HttpImageItem, SensorImageItem,
    write_display_items,
};

fn normalized(case: &str) -> Vec<DisplayItem> {
    let mut items = case_items(case);
    items.iter_mut().for_each(DisplayItem::normalize);
    items.into_iter().map(forget).collect()
}

// Clippy only exempts `#[test]` bodies.
#[allow(clippy::panic)]
fn donut(item: Option<&mut DisplayItem>) -> &mut DonutItem {
    match item {
        Some(DisplayItem::Donut(donut)) => donut,
        other => panic!("{other:?}"),
    }
}

/// Observed: the charts, shape, guide and group without elements, and the empty and
/// full thresholds.
#[test]
fn charts_are_read_like_dotnet() {
    for case in ["chart_no_elements", "threshold_nil"] {
        let items = case_items(case).into_iter().map(forget).collect();
        assert_read_like_dotnet(case, items);
    }
}

/// Observed: sizes, thickness, step and span that are ignored, colors refused or given
/// their `#`; shapes and guides take anything.
#[test]
fn chart_setters_apply_as_in_dotnet() {
    assert_read_like_dotnet("chart_setters", normalized("chart_setters"));
}

/// Observed: `Radius` imposes both sides, unless a side follows it in the file, and
/// its double wraps as a 32 bit integer does.
#[test]
fn the_radius_of_a_donut_imposes_its_size() {
    let mut items = case_items("donut_radius");
    let first = donut(items.first_mut());
    assert_eq!((first.chart.width, first.chart.height), (101, 101));
    assert_read_like_dotnet("donut_radius", normalized("donut_radius"));
}

/// Observed: normalization reaches the items of nested groups.
#[test]
fn the_items_of_groups_are_normalized() {
    let items = normalized("group_children_setters");
    assert_read_like_dotnet("group_children_setters", items);
}

/// The counts written for the groups of a list.
fn counts(list: &DisplayItems) -> Vec<String> {
    let text = String::from_utf8(write_display_items(list)).unwrap_or_default();
    let count = |line: &str| {
        let value = line.trim().strip_prefix("<DisplayItemsCount>")?;
        Some(value.strip_suffix("</DisplayItemsCount>")?.to_owned())
    };
    text.lines().filter_map(count).collect()
}

/// Observed: .NET keeps a wrong count that follows the items, and replaces one that
/// precedes them. What it ignores among them is kept and not counted.
#[test]
fn a_wrong_count_of_a_group_is_read_like_dotnet() {
    let mut list = load("oracle/read_group_count.in.xml");
    assert_eq!(counts(&list), ["7", "7"]);
    list.normalize();
    assert_eq!(counts(&list), ["7", "1"]);
    let Some(DisplayItem::Group(group)) = list.items.first() else {
        panic!("{list:?}");
    };
    assert!(matches!(group.items.get(1), Some(DisplayItem::Opaque(o))
        if o.element().name() == "Stranger"));
}

/// Deduced from `GroupDisplayItem.cs`: the count follows the items once they change. A
/// file without one is not given one before that.
#[test]
fn the_count_of_a_group_is_kept_until_its_items_change() {
    let source = text_of("oracle/read_group_count.out.xml");
    let without = source.replace("    <DisplayItemsCount>7</DisplayItemsCount>\n", "");
    assert_ne!(without, source);
    for (text, before) in [(&source, vec!["7", "1"]), (&without, vec!["1"])] {
        assert_kept(text);
        let mut list = parse(text);
        assert_eq!(counts(&list), before);
        let Some(DisplayItem::Group(group)) = list.items.first_mut() else {
            panic!("{list:?}");
        };
        group.items.push(DisplayItem::Text(Default::default()));
        assert_eq!(counts(&list), ["2", "1"]);
    }
}

/// Deduced: a file whose radius disagrees with its width is kept until normalized, and
/// a resized donut gets the radius .NET would compute.
#[test]
fn a_radius_is_kept_until_the_size_changes() {
    let source = text_of("oracle/donut_custom.xml");
    let odd = source.replace("<Radius>60</Radius>", "<Radius>70</Radius>");
    let without = source.replace("    <Radius>60</Radius>\r\n", "");
    for text in [&odd, &without] {
        assert_ne!(*text, source);
        assert_kept(text);
        let mut list = parse(text);
        donut(list.items.first_mut()).chart.width = 200;
        let written = write_display_items(&list);
        let written = String::from_utf8_lossy(&written);
        assert!(written.contains("<Radius>100</Radius>"), "{written}");
    }
    let mut list = parse(&odd);
    list.normalize();
    let donut = donut(list.items.first_mut());
    assert_eq!((donut.chart.width, donut.chart.height), (140, 140));
    assert_eq!(donut.radius(), 70);
}

/// Deduced: the setter of `LayerColor` belongs to every image, those of a gauge too.
#[test]
fn every_layer_color_gets_its_mark() {
    let mut frame = common::frame("0.png");
    frame.image.layer_color = "123456".into();
    let mut gauge = GaugeItem::default();
    gauge.images.push(GaugeImage::Image(frame));
    let mut web = HttpImageItem::default();
    web.image.layer_color = "abc".into();
    let mut ranged = SensorImageItem::default();
    ranged.image.layer_color = "abc".into();
    let mut items = [
        DisplayItem::Gauge(gauge),
        DisplayItem::HttpImage(web),
        DisplayItem::SensorImage(ranged),
    ];
    items.iter_mut().for_each(DisplayItem::normalize);
    let [
        DisplayItem::Gauge(gauge),
        DisplayItem::HttpImage(web),
        DisplayItem::SensorImage(ranged),
    ] = &items
    else {
        panic!("{items:?}");
    };
    assert!(matches!(gauge.images.first(), Some(GaugeImage::Image(i))
        if i.image.layer_color == "#123456"));
    assert_eq!(web.image.layer_color, "#abc");
    assert_eq!(ranged.image.layer_color, "#abc");
}

/// Observed: a donut as the program saves a new one, 400 by 50 with a radius of 200,
/// is 400 by 400 once read.
#[test]
fn a_saved_new_donut_becomes_square() {
    let mut list = load("oracle/donut_default.xml");
    list.normalize();
    let donut = donut(list.items.first_mut());
    assert_eq!((donut.chart.width, donut.chart.height), (400, 400));
}
