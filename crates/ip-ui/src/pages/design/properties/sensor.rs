//! The properties of a sensor shown as text (`SensorProperties.xaml`).

use eframe::egui::{TextEdit, Ui};
use ip_model::{SensorItem, SensorValueType};

use crate::text::properties as text;
use crate::widgets::{choice, color_field, help, number};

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

fn modifiers(ui: &mut Ui, item: &mut SensorItem) {
    let label = if item.division_toggle {
        text::DIVISOR
    } else {
        text::MULTIPLIER
    };
    number(ui, label, &mut item.multiplication_modifier, 1.0..=f64::MAX);
    ui.checkbox(&mut item.division_toggle, text::DIVIDE);
    let any = f64::MIN..=f64::MAX;
    number(ui, text::MODIFIER, &mut item.addition_modifier, any);
    help(ui, text::MODIFIER_HINT);
}

fn overrides(ui: &mut Ui, item: &mut SensorItem) {
    ui.checkbox(&mut item.override_precision, text::OVERRIDE_PRECISION);
    ui.add_enabled_ui(item.override_precision, |ui| {
        number(ui, text::PRECISION, &mut item.precision, 0..=3);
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

fn thresholds(ui: &mut Ui, item: &mut SensorItem) {
    let range = 0.0..=f64::MAX;
    number(ui, text::THRESHOLD_1, &mut item.threshold1, range.clone());
    color_field(ui, text::THRESHOLD_1_COLOR, &mut item.threshold1_color);
    number(ui, text::THRESHOLD_2, &mut item.threshold2, range);
    color_field(ui, text::THRESHOLD_2_COLOR, &mut item.threshold2_color);
}

pub(super) fn show(ui: &mut Ui, item: &mut SensorItem) {
    ui.horizontal(|ui| {
        ui.label(text::SENSOR);
        ui.strong(&item.binding.sensor_name);
    });
    let binding = &item.binding;
    let source = text::sensor_source(&binding.sensor_type, binding.hw_info_remote_index);
    help(ui, &source);
    switches(ui, item);
    readings(ui, &mut item.binding.value_type);
    modifiers(ui, item);
    overrides(ui, item);
    thresholds(ui, item);
}
