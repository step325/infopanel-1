//! A running host, read back: notifications, answers and errors. Everything here is
//! observed by the oracle.

#![allow(clippy::unwrap_used)]
#![allow(unused_must_use)] // some calls are made only to take an id

mod common;

use common::{SOON, drain, ends, recording};
use ip_plugins::{ConfigValue, Error, Notification, SensorBatch};

fn updates(notifications: &[Notification]) -> Vec<&SensorBatch> {
    let batches = notifications.iter().filter_map(|n| match n {
        Notification::SensorUpdate(batches) => Some(batches),
        _ => None,
    });
    batches.flatten().collect()
}

#[test]
fn updates_resizes_errors_and_performance_of_the_full_session() {
    let (_client, mut dispatcher, _sent) = ends(recording("session.host"));
    let notifications = drain(&mut dispatcher);

    let updates = updates(&notifications);
    let mut changed = updates.iter().flat_map(|b| &b.updates);
    let load = changed.rfind(|u| u.entry_id == "load").unwrap();
    assert_eq!(load.sensor_value.as_ref().unwrap().value, 80.0);
    let image = notifications.iter().find_map(|n| match n {
        Notification::ImageResize { plugin_id, image } => Some((plugin_id, image)),
        _ => None,
    });
    let (plugin, image) = image.unwrap();
    assert_eq!((plugin.as_str(), image.name.as_str()), ("wire", "canvas")); // the id, not the name
    assert_eq!((image.width, image.height, image.buffer_size), (6, 3, 160));
    assert!(image.mmf_name.ends_with(".v1"));
    let errors = notifications.iter().filter_map(|n| match n {
        Notification::PluginError { message, .. } => Some(message.as_str()),
        _ => None,
    });
    assert_eq!(
        errors.collect::<Vec<_>>(),
        [
            "no hardware",
            "Config 'title' apply failed: boom °",
            "Action 'Fail' failed: boom °"
        ]
    );
    assert!(
        notifications
            .iter()
            .any(|n| matches!(n, Notification::Performance(p) if p.len() == 2))
    );
}

/// The host started as a separate program closes the pipe instead of answering `ShutdownAsync`.
#[test]
fn answers_of_the_full_session_and_a_shutdown_without_answer() {
    let (client, mut dispatcher, _sent) = ends(recording("session.host"));
    let initialize = client.initialize().unwrap(); // id 2
    let change = client.invoke_action("wire", "Change").unwrap();
    let before = client.config_properties("wire").unwrap();
    let ghost = client.config_properties("ghost").unwrap();
    let after = client.apply_config("wire", "flag", &ConfigValue::Boolean(false));
    for _ in 0..14 {
        client.invoke_action("wire", "x").unwrap(); // ids 7 to 20
    }
    let shutdown = client.shutdown().unwrap(); // id 21, never answered
    drain(&mut dispatcher);

    assert_eq!(initialize.wait(SOON).unwrap().len(), 2);
    change.wait(SOON).unwrap();
    assert_eq!(before.wait(SOON).unwrap()[1].value, 5);
    assert!(ghost.wait(SOON).unwrap().is_empty());
    assert_eq!(after.unwrap().wait(SOON).unwrap()[1].value, 0);
    shutdown.wait(SOON).unwrap();
}

#[test]
fn errors_of_the_protocol_carry_code_and_message() {
    let (client, mut dispatcher, sent) = ends(recording("errors.host"));
    let initialize = client.initialize().unwrap();
    let unknown = client.config_properties("any").unwrap(); // takes the second id
    drain(&mut dispatcher);

    let failed = initialize.wait(SOON).unwrap_err();
    assert!(matches!(&failed, Error::Remote { code: -32000, message }
        if message.starts_with("Dependency resolution failed")));
    assert!(matches!(
        unknown.wait(SOON),
        Err(Error::Remote { code: -32601, .. })
    ));
    assert!(sent.text().contains(r#""id":3"#));
}
