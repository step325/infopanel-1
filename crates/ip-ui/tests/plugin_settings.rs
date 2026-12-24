//! The settings of a plugin (`PluginProperties.xaml:16-119`, `PluginsViewModel.cs:289-530`).
//! Nearest: `actions_reload_and_the_config_file_are_reached` (`plugins.rs`), about the
//! buttons of a module; the fields need one module for each case.

// Clippy only exempts `#[test]` bodies, not the helpers of a test file.
#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::*;
use egui_kittest::kittest::Queryable;
use ip_plugins::{ConfigProperty, ConfigType, ConfigValue, Origin};
use ip_ui::{PluginRequest, Request};
use serde_json::json;

fn page(dir: &TempDir, properties: Vec<ConfigProperty>) -> Ui {
    let mut module = module("m");
    module.config_properties = properties;
    let cards = vec![card("InfoPanel.Mine", Origin::External, module)];
    plugins_page(dir, cards, |_| {})
}

/// The values sent, with their keys.
fn sent(ui: &Ui) -> Vec<(String, ConfigValue)> {
    let setting = |request: &Request| match request {
        Request::Plugin(PluginRequest::Setting {
            key,
            plugin_id,
            property,
            value,
        }) => {
            assert_eq!(
                (key.as_str(), plugin_id.as_str()),
                ("key-InfoPanel.Mine", "m")
            );
            Some((property.clone(), value.clone()))
        }
        _ => None,
    };
    requests(ui).iter().filter_map(setting).collect()
}

fn one(key: &str, value: ConfigValue) -> (String, ConfigValue) {
    (key.to_owned(), value)
}

#[test]
fn a_text_is_sent_when_its_box_is_left() {
    let dir = TempDir::new();
    let mut ui = page(
        &dir,
        vec![property("City", ConfigType::String, json!("Roma"))],
    );
    type_in(&mut ui, "City", "Torino");
    assert!(sent(&ui).is_empty(), "not while typing");
    ui.key_press(eframe::egui::Key::Tab);
    ui.run();
    assert_eq!(sent(&ui), [one("City", ConfigValue::Text("Torino".into()))]);
}

#[test]
fn a_whole_number_is_rounded_to_even_and_kept_inside_its_limits() {
    let dir = TempDir::new();
    let count = ConfigProperty {
        min_value: Some(0.5),
        max_value: Some(10.5),
        ..property("Count", ConfigType::Integer, json!(3))
    };
    let mut ui = page(&dir, vec![count]);
    write_number(&mut ui, "Count", "2.5");
    write_number(&mut ui, "Count", "99");
    write_number(&mut ui, "Count", "-4");
    let values = [2, 10, 1].map(|n| one("Count", ConfigValue::Integer(n)));
    assert_eq!(sent(&ui), values);
    click(&mut ui, "Increase Count");
    assert_eq!(
        sent(&ui)[3],
        one("Count", ConfigValue::Integer(2)),
        "a step of 1"
    );
}

#[test]
fn a_decimal_number_keeps_two_decimals_and_steps_by_a_tenth() {
    let dir = TempDir::new();
    let ratio = property("Ratio", ConfigType::Double, json!(0.5));
    let mut ui = page(&dir, vec![ratio]);
    click(&mut ui, "Increase Ratio");
    write_number(&mut ui, "Ratio", "1.237");
    write_number(&mut ui, "Ratio", "nonsense");
    let values = [0.6, 1.24].map(|n| one("Ratio", ConfigValue::Double(n)));
    assert_eq!(sent(&ui), values);
}

#[test]
fn a_switch_and_a_list_act_at_once() {
    let dir = TempDir::new();
    let mode = ConfigProperty {
        options: Some(vec!["Fast".to_owned(), "Slow".to_owned()]),
        ..property("Mode", ConfigType::Choice, json!("Fast"))
    };
    let flag = property("Flag", ConfigType::Boolean, json!(false));
    let mut ui = page(&dir, vec![flag, mode]);
    click(&mut ui, "Flag");
    choose(&mut ui, "Mode", "Slow");
    let flag = one("Flag", ConfigValue::Boolean(true));
    let mode = one("Mode", ConfigValue::Text("Slow".into()));
    assert_eq!(sent(&ui), [flag, mode]);
    // Shown until the host answers.
    let module = &ui.state().state().plugins.cards[0].modules[0];
    let shown: Vec<_> = module.config_properties.iter().map(|p| &p.value).collect();
    assert_eq!(shown, [&json!(true), &json!("Slow")]);
}

/// The program answers with every setting, the changed one too: what the plugin refused
/// is shown as it is (the original keeps the typed one).
#[test]
fn the_answer_of_the_host_is_what_is_shown() {
    let dir = TempDir::new();
    let count = property("Count", ConfigType::Integer, json!(3));
    let mut ui = page(&dir, vec![count.clone()]);
    write_number(&mut ui, "Count", "50");
    let cards = &mut ui.state_mut().state_mut().plugins.cards;
    assert_eq!(cards[0].modules[0].config_properties[0].value, json!(50));
    cards[0].modules[0].config_properties = vec![count];
    ui.run();
    enter(&mut ui, "Count");
    let value = ui.get_by_role_and_label(eframe::egui::accesskit::Role::SpinButton, "Count");
    assert_eq!(value.value().as_deref(), Some("3"));
}

/// Limits a plugin declares badly must not end the program: `f64::clamp` panics on them.
#[test]
fn limits_the_wrong_way_round_or_not_numbers_do_not_break_the_field() {
    let dir = TempDir::new();
    let odd = ConfigProperty {
        min_value: Some(10.0),
        max_value: Some(1.0),
        step: Some(f64::NAN),
        ..property("Odd", ConfigType::Double, json!("NaN"))
    };
    let unknown = ConfigProperty {
        min_value: Some(f64::NAN),
        ..property("Free", ConfigType::Integer, json!(null))
    };
    let mut ui = page(&dir, vec![odd, unknown]);
    write_number(&mut ui, "Odd", "5");
    write_number(&mut ui, "Free", "7");
    let odd = one("Odd", ConfigValue::Double(1.0));
    assert_eq!(sent(&ui), [odd, one("Free", ConfigValue::Integer(7))]);
}

#[test]
fn two_plugins_with_the_same_setting_have_fields_of_their_own() {
    let dir = TempDir::new();
    let mut first = module("m");
    first.config_properties = vec![property("Name", ConfigType::String, json!("a"))];
    let mut second = module("n");
    second.config_properties = vec![property("Name", ConfigType::String, json!("b"))];
    let cards = vec![
        card("InfoPanel.One", Origin::External, first),
        card("InfoPanel.Two", Origin::External, second),
    ];
    let ui = plugins_page(&dir, cards, |_| {});
    let role = eframe::egui::accesskit::Role::TextInput;
    let boxes = ui.query_all_by_role(role);
    let values: Vec<_> = boxes.filter_map(|node| node.value()).collect();
    assert_eq!(values, ["a", "b"]);
}
