//! Every property away from its default, both ways, against the oracle (`Values.cs`).
mod common;

use common::{custom_base, custom_style, forget, load, saved, text_of};
use ip_model::{
    CalendarItem, ClockItem, DisplayItem, Layout, SensorBinding, SensorItem, SensorType,
    SensorValueType, TableSensorItem, TextItem,
};

fn check(file: &str, item: DisplayItem) {
    assert_eq!(saved(vec![item.clone()]), text_of(file), "{file}");
    let read: Vec<DisplayItem> = load(file).items.into_iter().map(forget).collect();
    assert_eq!(read, vec![item], "{file}");
}

#[test]
fn text_clock_and_calendar() {
    let (base, style, layout) = (custom_base(), custom_style(), Layout::default());
    let text = TextItem {
        base: base.clone(),
        style: style.clone(),
        layout: layout.clone(),
    };
    check("oracle/text_custom.xml", DisplayItem::Text(text));
    let clock = ClockItem {
        base: base.clone(),
        style: style.clone(),
        format: "HH:mm".into(),
        layout: layout.clone(),
    };
    check("oracle/clock_custom.xml", DisplayItem::Clock(clock));
    let calendar = CalendarItem {
        base,
        style,
        format: "dddd, MMMM d, yyyy".into(),
        layout,
    };
    check(
        "oracle/calendar_custom.xml",
        DisplayItem::Calendar(calendar),
    );
}

#[test]
fn sensor() {
    let binding = SensorBinding {
        value_type: SensorValueType::Average,
        sensor_name: "CPU Package".into(),
        sensor_type: SensorType::Libre,
        hw_info_remote_index: 2,
        id: u32::MAX,
        instance: 1,
        entry_id: 134_217_728,
        libre_sensor_id: "/amdcpu/0/temperature/2".into(),
        plugin_sensor_id: "/plugin/x".into(),
    };
    let item = SensorItem {
        base: custom_base(),
        style: custom_style(),
        binding,
        threshold1: 60.5,
        threshold1_color: "#FFFF00".into(),
        threshold2: 1e20,
        threshold2_color: "#FF0000".into(),
        show_name: true,
        unit: "°C".into(),
        override_unit: true,
        show_unit: false,
        auto_scale: true,
        separate_unit_with_space: true,
        override_precision: true,
        precision: 3,
        show_thousands_separator: true,
        addition_modifier: -0.1,
        absolute_addition: false,
        multiplication_modifier: 1e-5,
        division_toggle: true,
        layout: Layout::default(),
    };
    check("oracle/sensor_custom.xml", DisplayItem::Sensor(item));
}

#[test]
fn table_sensor() {
    let item = TableSensorItem {
        base: custom_base(),
        style: custom_style(),
        value_type: SensorValueType::Max,
        sensor_name: "Processes".into(),
        sensor_type: SensorType::HwInfo,
        plugin_sensor_id: "/system/processes/table".into(),
        max_rows: 5,
        show_header: false,
        table_format: "0:120|1:60".into(),
        layout: Layout::default(),
    };
    check("oracle/table_custom.xml", DisplayItem::TableSensor(item));
}
