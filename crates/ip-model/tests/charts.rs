//! Charts, shape, guide and group with every property away from its default, against
//! the oracle (`ShapeValues.cs`). `custom.rs` and `images.rs` do the same for the other
//! types and are full.
mod common;

use common::{arial, assert_kept, custom_base, forget, load, saved, text_of};
use ip_model::{
    BarItem, ChartProperties, DisplayItem, DonutItem, GradientType, GraphItem, GraphType,
    GroupItem, GuideItem, ItemBase, SensorBinding, SensorType, SensorValueType, ShapeItem,
    ShapeType, TextItem,
};

/// Observed: written and read as .NET does.
fn check(file: &str, item: DisplayItem) {
    assert_eq!(saved(vec![item.clone()]), text_of(file), "{file}");
    let read: Vec<DisplayItem> = load(file).items.into_iter().map(forget).collect();
    assert_eq!(read, vec![item], "{file}");
}

fn binding() -> SensorBinding {
    SensorBinding {
        value_type: SensorValueType::Min,
        sensor_name: "CPU Package".into(),
        sensor_type: SensorType::Libre,
        hw_info_remote_index: 2,
        id: u32::MAX,
        instance: 1,
        entry_id: 134_217_728,
        libre_sensor_id: "/amdcpu/0/load/0".into(),
        plugin_sensor_id: "/plugin/x".into(),
    }
}

/// The chart properties of the three custom files, thresholds left empty.
fn chart() -> ChartProperties {
    ChartProperties {
        min_value: -5,
        max_value: 250,
        auto_value: true,
        width: 320,
        height: 64,
        flip_x: true,
        frame: false,
        frame_color: "#80112233".into(),
        background: false,
        background_color: "#123456".into(),
        color: "#abc".into(),
        threshold: None,
        threshold_color: "#FFFF00".into(),
        threshold2: None,
        threshold2_color: "#00FF00".into(),
    }
}

fn graph() -> GraphItem {
    let mut chart = chart();
    chart.threshold = Some(60.5);
    chart.threshold2 = Some(1e20);
    GraphItem {
        base: custom_base(),
        binding: binding(),
        chart,
        graph_type: GraphType::Histogram,
        thickness: 5,
        step: 9,
        fill: false,
        fill_color: "#80FF0000".into(),
        ..GraphItem::default()
    }
}

fn donut() -> DonutItem {
    let mut chart = chart();
    (chart.width, chart.height) = (120, 120);
    chart.threshold = Some(-0.5);
    DonutItem {
        base: custom_base(),
        binding: binding(),
        chart,
        thickness: 22,
        span: 270,
        ..DonutItem::default()
    }
}

fn shape() -> ShapeItem {
    ShapeItem {
        base: custom_base(),
        shape_type: ShapeType::Star,
        width: 250,
        height: -80,
        corner_radius: 4,
        show_frame: false,
        frame_thickness: 2,
        frame_color: "red".into(),
        show_fill: false,
        fill_color: "#01020304".into(),
        show_gradient: false,
        gradient_color: "#111111".into(),
        gradient_color2: String::new(),
        gradient_type: GradientType::Spiral,
        gradient_angle: -90,
        gradient_animation_speed: 0,
        ..ShapeItem::default()
    }
}

fn named(name: &str, items: Vec<DisplayItem>) -> DisplayItem {
    let base = ItemBase {
        name: name.into(),
        ..ItemBase::default()
    };
    DisplayItem::Group(GroupItem {
        base,
        items,
        ..GroupItem::default()
    })
}

fn group() -> GroupItem {
    let mut first = TextItem {
        style: arial(),
        ..TextItem::default()
    };
    first.base.name = "first".into();
    let empty = named("Empty", Vec::new());
    let inner = named("Inner", vec![DisplayItem::Shape(shape()), empty]);
    GroupItem {
        base: custom_base(),
        items: vec![DisplayItem::Text(first), inner, DisplayItem::Donut(donut())],
        is_expanded: false,
        ..GroupItem::default()
    }
}

#[test]
fn charts() {
    check("oracle/graph_custom.xml", DisplayItem::Graph(graph()));
    let bar = BarItem {
        base: custom_base(),
        binding: binding(),
        chart: chart(),
        gradient: false,
        gradient_color: "#112233".into(),
        corner_radius: 7,
        ..BarItem::default()
    };
    check("oracle/bar_custom.xml", DisplayItem::Bar(bar));
    check("oracle/donut_custom.xml", DisplayItem::Donut(donut()));
}

#[test]
fn shape_guide_and_nested_groups() {
    check("oracle/shape_custom.xml", DisplayItem::Shape(shape()));
    let guide = GuideItem {
        base: custom_base(),
        length: 640,
        color: "#112233".into(),
        ..GuideItem::default()
    };
    check("oracle/guide_custom.xml", DisplayItem::Guide(guide));
    check("oracle/group_custom.xml", DisplayItem::Group(group()));
}

/// Deduced: a threshold set or emptied takes the form .NET gives it, and nothing else
/// changes.
#[test]
fn a_threshold_can_be_set_and_emptied() {
    let source = text_of("oracle/graph_default.xml");
    let empty = "<Threshold xsi:nil=\"true\" />";
    let full = source.replace(empty, "<Threshold>12.5</Threshold>");
    for (from, to, value) in [(&source, &full, Some(12.5)), (&full, &source, None)] {
        let mut list = common::parse(from);
        let Some(DisplayItem::Graph(graph)) = list.items.first_mut() else {
            panic!("{:?}", list.items);
        };
        graph.chart.threshold = value;
        let written = ip_model::write_display_items(&list);
        assert_eq!(String::from_utf8_lossy(&written), *to);
        assert_kept(to);
    }
}

/// Deduced: an item added to a group is written inside it and counted.
#[test]
fn an_item_added_to_a_group_is_counted() {
    let mut list = load("oracle/group_default.xml");
    let Some(DisplayItem::Group(group)) = list.items.first_mut() else {
        panic!("{:?}", list.items);
    };
    group.items.push(DisplayItem::Guide(GuideItem::default()));
    let written = ip_model::write_display_items(&list);
    let text = String::from_utf8_lossy(&written);
    assert!(text.contains("<DisplayItem xsi:type=\"GuideDisplayItem\">"));
    assert!(
        text.contains("<DisplayItemsCount>1</DisplayItemsCount>"),
        "{text}"
    );
}
