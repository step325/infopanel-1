//! Under the tree: the chosen sensor, its value and identifiers, and what can be made
//! of it (`SensorActions.xaml`, `PluginSensors.xaml`).

use eframe::egui::{Button, Ui};
use ip_dotnet::{Culture, NumberFormat, format_number};
use ip_editor::{NewItem, SensorKey, SensorShape, TreeContent, TreeNode};
use ip_model::Guid;
use ip_sensors::{HwInfoKey, Reading, SensorId, Value};

use crate::pages::Screen;
use crate::text::design as text;

fn find<'a>(nodes: &'a [TreeNode], key: &SensorKey) -> Option<&'a TreeNode> {
    nodes.iter().find_map(|node| match &node.content {
        TreeContent::Sensor(leaf) if leaf.pick.key == *key => Some(node),
        _ => find(&node.children, key),
    })
}

fn identity(key: &SensorKey) -> SensorId {
    match key {
        SensorKey::HwInfo {
            remote,
            id,
            instance,
            entry,
        } => SensorId::HwInfo(HwInfoKey {
            remote: *remote,
            id: *id,
            instance: *instance,
            entry: *entry,
        }),
        SensorKey::Libre(id) => SensorId::Libre(id.as_str().into()),
        SensorKey::Plugin(id) => SensorId::Plugin(id.as_str().into()),
    }
}

/// A number as `ToFormattedString` writes it (`DoubleExtensions.cs:11`): no decimals
/// for a whole one, else two without the zeros at the end. As there, only a point is
/// then dropped, so a language with a comma may leave it.
fn formatted(value: f64, numbers: &Culture) -> String {
    let whole = value == value.trunc();
    let format = NumberFormat::Fixed(Some(if whole { 0 } else { 2 }));
    let text = format_number(value, &format, numbers);
    if whole {
        return text;
    }
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The current value with its unit.
fn value_of(reading: &Reading, numbers: &Culture) -> String {
    let value = match &reading.value {
        Value::Number(values) => formatted(values.now, numbers),
        Value::Text(given) => given.to_string(),
        Value::Table(_) => text::TABLE_VALUE.to_owned(),
    };
    if reading.unit.is_empty() {
        value
    } else {
        format!("{value} {}", reading.unit)
    }
}

fn label(shape: SensorShape) -> &'static str {
    match shape {
        SensorShape::Value => text::AS_TEXT,
        SensorShape::Graph => text::AS_GRAPH,
        SensorShape::Bar => text::AS_BAR,
        SensorShape::Donut => text::AS_DONUT,
        SensorShape::Gauge => text::AS_GAUGE,
        SensorShape::Image => text::AS_IMAGE,
        SensorShape::HttpImage => text::AS_WEB_IMAGE,
        SensorShape::Table => text::AS_TABLE,
    }
}

fn details(ui: &mut Ui, screen: &Screen<'_>, node: &TreeNode, key: &SensorKey) {
    ui.strong(&node.name);
    let readings = &screen.state.sensors.readings;
    if let Some(reading) = readings.get(&identity(key)) {
        ui.horizontal(|ui| {
            ui.label(text::VALUE);
            ui.label(value_of(reading, &screen.state.numbers));
        });
    }
    for (name, value) in key.identifiers() {
        ui.weak(format!("{name}: {value}"));
    }
}

pub(super) fn show(ui: &mut Ui, screen: &mut Screen<'_>, guid: Guid, roots: &[TreeNode]) {
    let picked = screen.view.design.picked.clone();
    let found = picked.and_then(|key| find(roots, &key).map(|node| (key, node)));
    let Some((key, node)) = found else {
        ui.label(text::NO_SENSOR);
        return;
    };
    details(ui, screen, node, &key);
    let TreeContent::Sensor(leaf) = &node.content else {
        return;
    };
    let session = screen.state.sessions.get(&guid);
    let replaceable = session.is_some_and(|session| session.can_replace(&leaf.pick));
    let mut add = None;
    let mut replace = false;
    ui.horizontal_wrapped(|ui| {
        for shape in node.shapes() {
            if ui.button(label(shape)).clicked() {
                add = Some(NewItem::Sensor(shape, leaf.pick.clone()));
            }
        }
        replace = ui
            .add_enabled(replaceable, Button::new(text::REPLACE))
            .clicked();
    });
    if let Some(item) = add {
        super::add(screen, guid, &item);
    }
    if replace && let Some(session) = screen.state.sessions.get_mut(&guid) {
        session.replace_sensor(&leaf.pick);
    }
}

#[cfg(test)]
mod tests {
    use ip_dotnet::Culture;

    use super::formatted;

    // Observed: `tools/oracle/ui-design` runs the C# `ToFormattedString`.
    #[test]
    fn values_are_written_as_the_c_sharp_writes_them() {
        let cases = [
            (41.5, "41.5", "41,5"),
            (42.0, "42", "42"),
            (41.256, "41.26", "41,26"),
            (41.001, "41", "41,"),
            (0.004, "0", "0,"),
            (-0.004, "-0", "-0,"),
            (-12.5, "-12.5", "-12,5"),
            (1_234_567.0, "1234567", "1234567"),
            (f64::NAN, "NaN", "NaN"),
        ];
        for (value, invariant, italian) in cases {
            assert_eq!(formatted(value, &Culture::INVARIANT), invariant, "{value}");
            assert_eq!(formatted(value, &Culture::IT_IT), italian, "{value}");
        }
    }
}
