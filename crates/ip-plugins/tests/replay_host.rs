//! The start of a host, read back. Everything here is observed by the oracle.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{SOON, drain, ends, recording};
use ip_plugins::{ConfigType, Kind, Notification, PluginMetadata};

#[test]
fn start_reports_the_broken_plugin_then_the_list_then_answers() {
    let (client, mut dispatcher, _sent) = ends(recording("app-exe.host"));
    let initialize = client.initialize().unwrap();
    let shutdown = client.shutdown().unwrap();
    let notifications = drain(&mut dispatcher);

    assert!(matches!(
        &notifications[0],
        Notification::PluginError { plugin_id, message }
            if plugin_id == "broken" && message == "no hardware"
    ));
    let Notification::PluginsLoaded {
        plugins,
        containers,
    } = &notifications[1]
    else {
        panic!("expected the list of plugins");
    };
    assert_eq!(notifications.len(), 2);
    assert_eq!(initialize.wait(SOON).unwrap(), *plugins);
    shutdown.wait(SOON).unwrap(); // answered when the host is InfoPanel.exe
    assert_eq!(containers.keys().collect::<Vec<_>>(), ["bare", "wire"]);
    check_metadata(&plugins[0], &plugins[1]);
}

fn check_metadata(bare: &PluginMetadata, wire: &PluginMetadata) {
    assert_eq!(
        (bare.id.as_str(), bare.update_interval_ms),
        ("bare", 1000.0)
    );
    assert_eq!(bare.config_file_path, None);
    assert_eq!((wire.name.as_str(), wire.is_configurable), ("Wire °", true));
    let path = wire.config_file_path.as_deref().unwrap();
    assert!(
        path.ends_with("/InfoPanel/plugins/wire.config.json"),
        "{path}"
    );
    let actions: Vec<_> = wire
        .actions
        .iter()
        .map(|a| a.method_name.as_str())
        .collect();
    assert_eq!(actions, ["Change", "Grow", "Fail"]);
    let [flag, count, ratio, _, mode, nothing] = &wire.config_properties[..] else {
        panic!("six properties expected");
    };
    assert_eq!(flag.description.as_deref(), Some("Enabled"));
    assert_eq!(
        (count.kind, count.max_value),
        (ConfigType::Integer, Some(10.0))
    );
    assert_eq!(ratio.min_value, Some(f64::NEG_INFINITY));
    assert_eq!(
        mode.options.as_deref(),
        Some(&["a".to_owned(), "b".to_owned()][..])
    );
    assert!(nothing.value.is_null() && nothing.options.is_none());
    let image = &wire.image_descriptors[0];
    assert_eq!((image.width, image.height, image.buffer_size), (4, 2, 80));
    assert!(
        image.mmf_name.ends_with(".wire.canvas"),
        "{}",
        image.mmf_name
    );
}

#[test]
fn entries_of_every_kind_and_their_special_values() {
    let (_client, mut dispatcher, _sent) = ends(recording("app-exe.host"));
    let notifications = drain(&mut dispatcher);
    let Notification::PluginsLoaded { containers, .. } = &notifications[1] else {
        panic!("expected the list of plugins");
    };
    assert!(containers["bare"][0].is_ephemeral_path);
    let values = &containers["wire"][0].entries;
    let entry = |id: &str| values.iter().find(|e| e.id == id).unwrap();
    let number = |id: &str| entry(id).sensor_value.clone().unwrap();
    assert!(number("nan").value.is_nan() && number("nan").value_avg.is_nan());
    assert_eq!(number("high").value_max, f32::INFINITY);
    assert_eq!(number("low").value, f32::NEG_INFINITY);
    assert_eq!(
        (number("high").unit, number("low").unit),
        (None, Some(String::new()))
    );
    assert_eq!((number("tenth").value, number("huge").value), (0.1, 1e20));
    assert_eq!(entry("late").text_value, None);
    assert_eq!(entry("marker").kind, Kind::Other);

    let table = entry("table").table_value.clone().unwrap();
    assert_eq!(table.columns, ["Process", "CPU", "Extra"]);
    let cell = &table.rows[0][1];
    assert_eq!(
        (cell.kind, cell.sensor_unit.as_deref()),
        (Kind::Sensor, Some("%"))
    );
    assert_eq!(table.rows[1][1].text_value.as_deref(), Some("5"));
    assert!(
        entry("empty")
            .table_value
            .clone()
            .unwrap()
            .columns
            .is_empty()
    );

    let image = &containers["wire"][1].entries[0];
    assert_eq!(
        image.text_value.as_deref(),
        Some("plugin-image://wire/canvas")
    );
}
