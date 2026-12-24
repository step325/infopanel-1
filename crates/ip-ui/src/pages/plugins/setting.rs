//! One setting of a plugin, with the control of its type (`PluginProperties.xaml:16-119`).

use eframe::egui::Ui;
use ip_plugins::{ConfigProperty, ConfigType, ConfigValue};

use crate::number::{SettingRef, Target, field, line_to};
use crate::pages::Screen;
use crate::plugins::{number_of, rule};
use crate::widgets::{choice, help};

/// A value as `ToString` shows it.
fn text_of(property: &ConfigProperty) -> String {
    match &property.value {
        serde_json::Value::String(text) => text.clone(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub(super) fn show(
    ui: &mut Ui,
    screen: &mut Screen<'_>,
    (key, plugin_id): (&str, &str),
    property: &ConfigProperty,
) {
    let label = property.display_name.as_str();
    let at = (key, plugin_id, property.key.as_str());
    let target = || Target::Setting(SettingRef::new(at, property.kind));
    match property.kind {
        ConfigType::String => line_to(ui, label, &text_of(property), target()),
        ConfigType::Integer | ConfigType::Double => {
            let value = number_of(&property.value);
            field(ui, label, rule(property), value, target());
        }
        ConfigType::Boolean => {
            let mut on = property.value.as_bool().unwrap_or(false);
            if ui.checkbox(&mut on, label).changed() {
                screen.state.change_setting(at, ConfigValue::Boolean(on));
            }
        }
        ConfigType::Choice => {
            let current = text_of(property);
            let mut chosen = current.clone();
            let options = property.options.iter().flatten();
            let options = options.map(|option| (option.clone(), option.clone()));
            choice(ui, label, &mut chosen, current.clone(), options);
            if chosen != current {
                screen.state.change_setting(at, ConfigValue::Text(chosen));
            }
        }
    }
    if let Some(description) = &property.description {
        help(ui, description);
    }
}
