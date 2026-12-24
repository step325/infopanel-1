//! Each boolean of an item lands in its own field. The nearest tests are those of
//! `custom.rs`, which cannot tell them apart: there every boolean of a class takes the
//! value away from its default, so two swapped fields read the same.
mod common;
mod flags;

use common::{parse, saved};
use flags::{booleans, flipped};
use ip_model::DisplayItem;

type Toggle = fn(&mut DisplayItem);

/// The element of a boolean and the change of the field it must be read into.
macro_rules! flag {
    ($name:literal, $variant:ident, $($field:ident).+) => {
        ($name, (|item: &mut DisplayItem| {
            if let DisplayItem::$variant(item) = item {
                item.$($field).+ ^= true;
            }
        }) as Toggle)
    };
}

/// Flips one element at a time in the file of a new item: only its field must follow.
/// The booleans not listed are those of the parts checked on another type.
fn check(item: DisplayItem, flags: &[(&str, Toggle)], elsewhere: &[&str]) {
    let text = saved(vec![item]);
    let listed = |name: &&str| flags.iter().any(|(flag, _)| flag == name);
    for name in booleans(&text) {
        assert!(
            listed(&name) || elsewhere.contains(&name),
            "{name} is not checked"
        );
    }
    for (name, toggle) in flags {
        let mut expected = parse(&text).items;
        expected.iter_mut().for_each(toggle);
        assert_eq!(parse(&flipped(&text, name, 0)).items, expected, "{name}");
    }
}

const BASE: [&str; 2] = ["Hidden", "IsLocked"];
const STYLE: [&str; 11] = [
    "Bold",
    "Italic",
    "Underline",
    "Strikeout",
    "Uppercase",
    "RightAlign",
    "CenterAlign",
    "Wrap",
    "Ellipsis",
    "Marquee",
    "GlowEnabled",
];
const CHART: [&str; 4] = ["AutoValue", "FlipX", "Frame", "Background"];
const IMAGE: [&str; 4] = ["RelativePath", "Cache", "Layer", "ShowPanel"];

/// Deduced from the names of the elements: the parts every text item shares.
#[test]
fn the_booleans_of_the_base_and_the_style() {
    let flags = [
        flag!("Hidden", Text, base.hidden),
        flag!("IsLocked", Text, base.is_locked),
        flag!("Bold", Text, style.bold),
        flag!("Italic", Text, style.italic),
        flag!("Underline", Text, style.underline),
        flag!("Strikeout", Text, style.strikeout),
        flag!("Uppercase", Text, style.uppercase),
        flag!("RightAlign", Text, style.right_align),
        flag!("CenterAlign", Text, style.center_align),
        flag!("Wrap", Text, style.wrap),
        flag!("Ellipsis", Text, style.ellipsis),
        flag!("Marquee", Text, style.marquee),
        flag!("GlowEnabled", Text, style.glow_enabled),
    ];
    check(DisplayItem::Text(Default::default()), &flags, &[]);
}

/// Deduced: sensors and tables.
#[test]
fn the_booleans_of_sensors_and_tables() {
    let flags = [
        flag!("ShowName", Sensor, show_name),
        flag!("OverrideUnit", Sensor, override_unit),
        flag!("ShowUnit", Sensor, show_unit),
        flag!("AutoScale", Sensor, auto_scale),
        flag!("SeparateUnitWithSpace", Sensor, separate_unit_with_space),
        flag!("OverridePrecision", Sensor, override_precision),
        flag!("ShowThousandsSeparator", Sensor, show_thousands_separator),
        flag!("AbsoluteAddition", Sensor, absolute_addition),
        flag!("DivisionToggle", Sensor, division_toggle),
    ];
    let shared = [&BASE[..], &STYLE[..]].concat();
    check(DisplayItem::Sensor(Default::default()), &flags, &shared);
    let flags = [flag!("ShowHeader", TableSensor, show_header)];
    check(
        DisplayItem::TableSensor(Default::default()),
        &flags,
        &shared,
    );
}

/// Deduced: charts.
#[test]
fn the_booleans_of_charts() {
    let flags = [
        flag!("AutoValue", Graph, chart.auto_value),
        flag!("FlipX", Graph, chart.flip_x),
        flag!("Frame", Graph, chart.frame),
        flag!("Background", Graph, chart.background),
        flag!("Fill", Graph, fill),
    ];
    check(DisplayItem::Graph(Default::default()), &flags, &BASE);
    let shared = [&BASE[..], &CHART[..]].concat();
    let flags = [flag!("Gradient", Bar, gradient)];
    check(DisplayItem::Bar(Default::default()), &flags, &shared);
    check(DisplayItem::Donut(Default::default()), &[], &shared);
}

/// Deduced: images, gauges, shapes and groups.
#[test]
fn the_booleans_of_the_other_items() {
    let flags = [
        flag!("RelativePath", Image, image.relative_path),
        flag!("Cache", Image, image.cache),
        flag!("Layer", Image, image.layer),
        flag!("ShowPanel", Image, image.show_panel),
    ];
    check(
        DisplayItem::Image(Default::default()),
        &flags,
        &["Hidden", "IsLocked", "ReadOnly"],
    );
    let shared = [&BASE[..], &IMAGE[..], &["ReadOnly"]].concat();
    check(DisplayItem::HttpImage(Default::default()), &[], &shared);
    check(DisplayItem::SensorImage(Default::default()), &[], &shared);
    let flags = [flag!("FlipX", Gauge, flip_x)];
    check(DisplayItem::Gauge(Default::default()), &flags, &BASE);
    let flags = [
        flag!("ShowFrame", Shape, show_frame),
        flag!("ShowFill", Shape, show_fill),
        flag!("ShowGradient", Shape, show_gradient),
    ];
    check(DisplayItem::Shape(Default::default()), &flags, &BASE);
    let flags = [flag!("IsExpanded", Group, is_expanded)];
    check(DisplayItem::Group(Default::default()), &flags, &BASE);
}
