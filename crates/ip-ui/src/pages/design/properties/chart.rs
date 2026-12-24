//! What the panels of the graph, the bar and the donut share: the sizes, the range, the
//! thresholds and the switches with a color. None of these fields has a `TextChanged`
//! handler in the original, so a typed number is taken when the box is left.

use eframe::egui::Ui;
use ip_editor::ItemId;
use ip_model::{ChartProperties, DisplayItem, Guid};

use crate::number::{Rule, Target, field};
use crate::text::{charts as text, properties};
use crate::widgets::color_field;

pub(super) type At = (Guid, ItemId);

/// The room the widest field of a column takes.
const COLUMN: f32 = 360.0;

/// Which of the two halves of a panel is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Half {
    First,
    Second,
}

/// The two halves of a panel side by side where there is room for them, else one under
/// the other: a field that overflows its column is covered by the next one.
pub(super) fn halves(ui: &mut Ui, mut draw: impl FnMut(&mut Ui, Half)) {
    if ui.available_width() >= 2.0 * COLUMN {
        ui.columns(2, |columns| {
            draw(&mut columns[0], Half::First);
            draw(&mut columns[1], Half::Second);
        });
        return;
    }
    ui.vertical(|ui| draw(ui, Half::First));
    ui.vertical(|ui| draw(ui, Half::Second));
}

fn chart_of(item: &mut DisplayItem) -> Option<&mut ChartProperties> {
    match item {
        DisplayItem::Graph(it) => Some(&mut it.chart),
        DisplayItem::Bar(it) => Some(&mut it.chart),
        DisplayItem::Donut(it) => Some(&mut it.chart),
        _ => None,
    }
}

/// A number of the item of `at`.
pub(super) fn number(
    ui: &mut Ui,
    at: At,
    label: &str,
    rule: Rule,
    value: f64,
    set: fn(&mut DisplayItem, f64),
) {
    field(ui, label, rule, value, Target::Item(at.0, at.1, set));
}

/// Width and height, which the setters refuse at zero and below.
pub(super) fn sizes(ui: &mut Ui, at: At, chart: &ChartProperties, large: f64) {
    let rule = Rule::size(i32::MAX).large(large);
    number(ui, at, text::WIDTH, rule, chart.width.into(), |item, v| {
        chart_of(item).into_iter().for_each(|c| c.width = v as i32);
    });
    number(
        ui,
        at,
        text::HEIGHT,
        rule,
        chart.height.into(),
        |item, v| {
            chart_of(item).into_iter().for_each(|c| c.height = v as i32);
        },
    );
}

/// The bounds of the values, which `Auto` takes from the values themselves.
pub(super) fn range(ui: &mut Ui, at: At, chart: &mut ChartProperties, large: f64) {
    let rule = Rule::whole(i32::MIN, i32::MAX).large(large);
    ui.add_enabled_ui(!chart.auto_value, |ui| {
        let min = chart.min_value.into();
        number(ui, at, text::MIN, rule, min, |item, v| {
            chart_of(item)
                .into_iter()
                .for_each(|c| c.min_value = v as i32);
        });
        let max = chart.max_value.into();
        number(ui, at, text::MAX, rule, max, |item, v| {
            chart_of(item)
                .into_iter()
                .for_each(|c| c.max_value = v as i32);
        });
    });
    ui.checkbox(&mut chart.auto_value, text::AUTO);
}

fn threshold(ui: &mut Ui, at: At, label: &str, value: Option<f64>, set: fn(&mut DisplayItem, f64)) {
    // An empty box is no threshold (`double?`).
    let rule = Rule::new(f64::MIN, f64::MAX).decimals(3).optional();
    ui.scope(|ui| number(ui, at, label, rule, value.unwrap_or(f64::NAN), set))
        .response
        .on_hover_text(text::THRESHOLD_HINT);
}

/// The two thresholds of a graph or a bar, with their colors.
pub(super) fn thresholds(ui: &mut Ui, at: At, chart: &mut ChartProperties) {
    threshold(
        ui,
        at,
        properties::THRESHOLD_1,
        chart.threshold,
        |item, v| {
            chart_of(item)
                .into_iter()
                .for_each(|c| c.threshold = (!v.is_nan()).then_some(v));
        },
    );
    color_field(
        ui,
        properties::THRESHOLD_1_COLOR,
        &mut chart.threshold_color,
    );
    threshold(
        ui,
        at,
        properties::THRESHOLD_2,
        chart.threshold2,
        |item, v| {
            chart_of(item)
                .into_iter()
                .for_each(|c| c.threshold2 = (!v.is_nan()).then_some(v));
        },
    );
    color_field(
        ui,
        properties::THRESHOLD_2_COLOR,
        &mut chart.threshold2_color,
    );
}

/// A switch and, under it, the color it uses.
pub(super) fn switched(ui: &mut Ui, label: &str, on: &mut bool, color: &str, value: &mut String) {
    ui.checkbox(on, label);
    color_field(ui, color, value);
}

/// The frame and the background, which every chart has.
pub(super) fn frame_and_background(ui: &mut Ui, chart: &mut ChartProperties) {
    switched(
        ui,
        text::SHOW_FRAME,
        &mut chart.frame,
        text::FRAME_COLOR,
        &mut chart.frame_color,
    );
    switched(
        ui,
        text::SHOW_BACKGROUND,
        &mut chart.background,
        text::BACKGROUND_COLOR,
        &mut chart.background_color,
    );
}
