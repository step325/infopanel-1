//! The properties of a sensor shown as text (`SensorProperties.xaml`).

use eframe::egui::{TextEdit, Ui};
use ip_editor::ItemId;
use ip_model::{DisplayItem, Guid, SensorItem, SensorValueType};

use crate::number::{Rule, Target, field};
use crate::text::properties as text;
use crate::widgets::{choice, color_field, help};

fn readings(ui: &mut Ui, value: &mut SensorValueType) {
    let names = [
        SensorValueType::Now,
        SensorValueType::Min,
        SensorValueType::Max,
        SensorValueType::Average,
    ];
    let shown = value.as_xml().to_owned();
    let options = names.map(|name| {
        let label = name.as_xml().to_owned();
        (name, label)
    });
    choice(ui, text::READING, value, shown, options);
}

fn switches(ui: &mut Ui, item: &mut SensorItem) {
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut item.absolute_addition, text::ABSOLUTE);
        ui.checkbox(&mut item.show_name, text::SHOW_NAME);
        ui.checkbox(&mut item.show_unit, text::SHOW_UNIT);
        ui.checkbox(&mut item.show_thousands_separator, text::THOUSANDS);
        ui.checkbox(&mut item.auto_scale, text::AUTO_SCALE);
        ui.checkbox(&mut item.separate_unit_with_space, text::UNIT_SPACE);
    });
}

/// Where a number of the sensor of `at` goes.
fn of(at: (Guid, ItemId), set: fn(&mut DisplayItem, f64)) -> Target {
    Target::Item(at.0, at.1, set)
}

fn modifiers(ui: &mut Ui, at: (Guid, ItemId), item: &mut SensorItem) {
    let label = if item.division_toggle {
        text::DIVISOR
    } else {
        text::MULTIPLIER
    };
    let target = of(at, |item, v| {
        if let DisplayItem::Sensor(sensor) = item {
            sensor.multiplication_modifier = v;
        }
    });
    // Six decimals, the default of `NumberBox`.
    let rule = Rule::new(1.0, f64::MAX).decimals(6);
    field(ui, label, rule, item.multiplication_modifier, target);
    ui.checkbox(&mut item.division_toggle, text::DIVIDE);
    let target = of(at, |item, v| {
        if let DisplayItem::Sensor(sensor) = item {
            sensor.addition_modifier = v;
        }
    });
    let rule = Rule::new(f64::MIN, f64::MAX).decimals(6).while_typing();
    field(ui, text::MODIFIER, rule, item.addition_modifier, target);
    help(ui, text::MODIFIER_HINT);
}

fn overrides(ui: &mut Ui, at: (Guid, ItemId), item: &mut SensorItem) {
    ui.checkbox(&mut item.override_precision, text::OVERRIDE_PRECISION);
    ui.add_enabled_ui(item.override_precision, |ui| {
        let target = of(at, |item, v| {
            if let DisplayItem::Sensor(sensor) = item {
                sensor.precision = v as i32;
            }
        });
        let value = item.precision.into();
        let rule = Rule::whole(0, 3).while_typing();
        field(ui, text::PRECISION, rule, value, target);
    });
    ui.checkbox(&mut item.override_unit, text::OVERRIDE_UNIT);
    ui.add_enabled_ui(item.override_unit, |ui| {
        ui.horizontal(|ui| {
            let name = ui.label(text::UNIT).id;
            ui.add(TextEdit::singleline(&mut item.unit).desired_width(90.0))
                .labelled_by(name);
        });
    });
}

fn thresholds(ui: &mut Ui, at: (Guid, ItemId), item: &mut SensorItem) {
    let rule = Rule::new(0.0, f64::MAX).decimals(3).while_typing();
    let first = of(at, |item, v| {
        if let DisplayItem::Sensor(sensor) = item {
            sensor.threshold1 = v;
        }
    });
    field(ui, text::THRESHOLD_1, rule, item.threshold1, first);
    color_field(ui, text::THRESHOLD_1_COLOR, &mut item.threshold1_color);
    let second = of(at, |item, v| {
        if let DisplayItem::Sensor(sensor) = item {
            sensor.threshold2 = v;
        }
    });
    field(ui, text::THRESHOLD_2, rule, item.threshold2, second);
    color_field(ui, text::THRESHOLD_2_COLOR, &mut item.threshold2_color);
}

pub(super) fn show(ui: &mut Ui, at: (Guid, ItemId), item: &mut SensorItem) {
    ui.horizontal(|ui| {
        ui.label(text::SENSOR);
        ui.strong(&item.binding.sensor_name);
    });
    let binding = &item.binding;
    let source = text::sensor_source(&binding.sensor_type, binding.hw_info_remote_index);
    help(ui, &source);
    switches(ui, item);
    readings(ui, &mut item.binding.value_type);
    modifiers(ui, at, item);
    overrides(ui, at, item);
    thresholds(ui, at, item);
}
