//! The panels of the graph, the bar and the donut (`Views/Components/Chart/`). Nearest:
//! `design_properties.rs`, about the text family; `design_fields.rs` has no chart.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use eframe::egui::{Modifiers, accesskit::Role};
use egui_kittest::kittest::Queryable;
use ip_model::{BarItem, DisplayItem, DonutItem, GraphItem, GraphType};

fn graph() -> DisplayItem {
    let mut item = GraphItem::default();
    item.binding.sensor_name = "CPU".into();
    DisplayItem::Graph(item)
}

#[test]
fn a_graph_has_its_numbers_and_switches() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, graph());
    assert!(shows(&ui, "CPU") && shows(&ui, "HWiNFO Sensor"));
    for (label, typed) in [
        ("Width", "640"),
        ("Height", "0"),
        ("Step", "6"),
        ("Thickness", "-1"),
    ] {
        write_number(&mut ui, label, typed);
    }
    let item = read!(&ui, DisplayItem::Graph);
    // Zero and less are refused, as by the setters of `ChartDisplayItem`.
    assert_eq!((item.chart.width, item.chart.height), (640, 50));
    assert_eq!((item.step, item.thickness), (6, 2));
    write_number(&mut ui, "Min", "-10");
    write_number(&mut ui, "Max", "90,6");
    let chart = read!(&ui, DisplayItem::Graph).chart;
    assert_eq!((chart.min_value, chart.max_value), (-10, 91));
}

#[test]
fn a_graph_has_its_colors_type_and_automatic_range() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, graph());
    for label in [
        "Flip Horizontally",
        "Fill Graph",
        "Show Frame",
        "Show Background",
    ] {
        click(&mut ui, label);
    }
    for (label, color) in [
        ("Graph Color", "#FF000001"),
        ("Fill color", "#FF000002"),
        ("Frame color", "#FF000003"),
        ("Background color", "#FF000004"),
        ("Threshold #1 Color", "#FF000005"),
        ("Threshold #2 Color", "#FF000006"),
    ] {
        write(&mut ui, label, color);
    }
    choose(&mut ui, "Type", "HISTOGRAM");
    drag_slider(&mut ui, "Rotation °", FAR);
    let item = read!(&ui, DisplayItem::Graph);
    let chart = &item.chart;
    assert!(chart.flip_x && !item.fill && !chart.frame && !chart.background);
    assert_eq!(chart.color, "#FF000001");
    assert_eq!(item.fill_color, "#FF000002");
    assert_eq!(chart.frame_color, "#FF000003");
    assert_eq!(chart.background_color, "#FF000004");
    assert_eq!(chart.threshold_color, "#FF000005");
    assert_eq!(chart.threshold2_color, "#FF000006");
    assert_eq!(
        (item.graph_type, item.base.rotation),
        (GraphType::Histogram, 180)
    );
    click(&mut ui, "Auto");
    assert!(read!(&ui, DisplayItem::Graph).chart.auto_value);
    for label in ["Min", "Max"] {
        assert!(disabled(&ui, Role::SpinButton, label), "{label}");
    }
}

#[test]
fn an_emptied_threshold_is_no_threshold() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, graph());
    let box_of = |ui: &Ui| {
        let found = ui.get_by_role_and_label(Role::SpinButton, "≥ Threshold #1");
        egui_kittest::kittest::NodeT::accesskit_node(&found).value()
    };
    assert_eq!(box_of(&ui).as_deref(), Some(""));
    write_number(&mut ui, "≥ Threshold #1", "70,5");
    write_number(&mut ui, "≥ Threshold #2", "90");
    let chart = read!(&ui, DisplayItem::Graph).chart;
    assert_eq!(
        (chart.threshold, chart.threshold2),
        (Some(70.5), Some(90.0))
    );
    write_number(&mut ui, "≥ Threshold #1", "abc");
    assert_eq!(
        read!(&ui, DisplayItem::Graph).chart.threshold,
        Some(70.5),
        "kept"
    );
    type_number(&mut ui, "≥ Threshold #1", "1");
    ui.key_press(eframe::egui::Key::Backspace);
    ui.run();
    ui.key_press(eframe::egui::Key::Tab);
    ui.run();
    assert_eq!(read!(&ui, DisplayItem::Graph).chart.threshold, None);
    // An empty box counts as 0 for the step, as `Value ?? 0`.
    click(&mut ui, "Increase ≥ Threshold #1");
    assert_eq!(read!(&ui, DisplayItem::Graph).chart.threshold, Some(1.0));
}

#[test]
fn a_bar_has_its_gradient_and_corners() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, DisplayItem::Bar(BarItem::default()));
    write_number(&mut ui, "Width", "200");
    write_number(&mut ui, "Height", "-1");
    write_number(&mut ui, "Corner Radius", "8");
    write_number(&mut ui, "≥ Threshold #1", "50");
    click(&mut ui, "Show Gradient");
    click(&mut ui, "Flip Horizontally");
    write(&mut ui, "Bar Color", "#FF000001");
    write(&mut ui, "Gradient color", "#FF000002");
    let item = read!(&ui, DisplayItem::Bar);
    assert_eq!(
        (item.chart.width, item.chart.height, item.corner_radius),
        (200, 50, 8)
    );
    assert_eq!(item.chart.threshold, Some(50.0));
    assert!(!item.gradient && item.chart.flip_x);
    assert_eq!(item.chart.color, "#FF000001");
    assert_eq!(item.gradient_color, "#FF000002");
    enter(&mut ui, "Width");
    ui.key_press(eframe::egui::Key::PageUp);
    ui.run();
    // `LargeChange="1"` in the `.xaml` of the bar.
    assert_eq!(read!(&ui, DisplayItem::Bar).chart.width, 201);
}

#[test]
fn the_radius_of_a_donut_is_both_its_sides() {
    let dir = TempDir::new();
    let mut ui = opened(&dir, DisplayItem::Donut(DonutItem::default()));
    write_number(&mut ui, "Radius", "60");
    write_number(&mut ui, "Thickness", "15");
    write_number(&mut ui, "Radius", "0");
    let item = read!(&ui, DisplayItem::Donut);
    assert_eq!(
        (item.chart.width, item.chart.height, item.radius()),
        (120, 120, 60)
    );
    assert_eq!(item.thickness, 15);
    drag_slider(&mut ui, "Span °", -FAR);
    assert_eq!(read!(&ui, DisplayItem::Donut).span, 1);
    drag_slider(&mut ui, "Span °", FAR);
    drag_slider(&mut ui, "Rotation °", -FAR);
    let item = read!(&ui, DisplayItem::Donut);
    assert_eq!((item.span, item.base.rotation), (360, -180));
    write(&mut ui, "Donut Color", "#FF000001");
    assert_eq!(read!(&ui, DisplayItem::Donut).chart.color, "#FF000001");
    // The panel of the original has no thresholds for a donut, which does not draw them.
    assert!(!says(&ui, "Threshold"));
}

#[test]
fn a_typed_number_goes_to_the_chart_it_was_typed_in() {
    let dir = TempDir::new();
    let named = |name: &str| {
        let mut item = BarItem::default();
        item.base.name = name.into();
        DisplayItem::Bar(item)
    };
    let mut ui = design(&dir, vec![named("a"), named("b")]);
    click_row(&mut ui, "a", Modifiers::NONE);
    type_number(&mut ui, "≥ Threshold #1", "33");
    click_row(&mut ui, "b", Modifiers::NONE);
    let thresholds: Vec<_> = session(&ui)
        .items()
        .iter()
        .map(|item| match item {
            DisplayItem::Bar(bar) => bar.chart.threshold,
            _ => panic!("not a bar"),
        })
        .collect();
    assert_eq!(thresholds, [Some(33.0), None]);
}
