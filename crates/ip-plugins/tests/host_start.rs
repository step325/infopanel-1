//! Starting a host: the handshake and what is told about it.

#![allow(clippy::unwrap_used)]

mod host_common;
mod image_memory;

use std::time::Duration;

use host_common::{PATIENCE, containers, plugins, rig, rig_with, spec, timings};
use image_memory::{TestMemory, TestOpener};
use ip_plugins::{HostEvent, HostState, Notification, PluginImages};
use serde_json::json;

#[test]
fn a_started_host_gives_its_plugins_and_containers() {
    let rig = rig();
    rig.manager.add(spec("p"), true).unwrap();
    let mut host = rig.next_host();
    assert_eq!(host.dll().to_str(), Some("/plugins/p/p.dll"));
    assert!(host.serve_initialize(plugins("p"), containers("p")));
    let seen = rig.until_running();
    let loaded = seen.iter().find_map(|event| match event {
        HostEvent::Loaded {
            key,
            plugins,
            containers,
        } => Some((key, plugins, containers)),
        _ => None,
    });
    let (key, plugins, containers) = loaded.unwrap();
    assert_eq!((key.as_str(), plugins[0].id.as_str()), ("p", "p"));
    assert_eq!(containers["p"][0].entries[0].id, "load");
    assert_eq!(rig.manager.plugins("p")[0].id, "p");
    assert_eq!(rig.manager.state("p"), Some(HostState::Running));
}

#[test]
fn without_the_loaded_notification_the_answer_is_used_and_there_are_no_containers() {
    let rig = rig();
    rig.manager.add(spec("p"), true).unwrap();
    let mut host = rig.next_host();
    let call = host.request().unwrap();
    assert_eq!(call.method, "InitializeAsync");
    host.reply(&call, plugins("p"));
    let seen = rig.until_running();
    assert!(seen.iter().any(|event| matches!(
        event,
        HostEvent::Loaded { containers, plugins, .. } if containers.is_empty() && plugins.len() == 1
    )));
}

#[test]
fn a_resize_that_arrives_before_the_plugins_are_known_is_not_lost() {
    let rig = rig();
    rig.manager.add(spec("p"), true).unwrap();
    let mut host = rig.next_host();
    let resized = json!({"Id": "canvas", "Name": "canvas", "Width": 6, "Height": 3,
        "MmfName": "second", "BufferSize": 160});
    let call = host.request().unwrap();
    host.notify("OnImageResize", json!(["p", resized]));
    host.notify("OnPluginsLoaded", json!([plugins("p"), containers("p")]));
    host.reply(&call, plugins("p"));
    // The host has closed the first memory: the images ask for the second only.
    let opener = TestOpener::with("second", TestMemory::filled(6, 3, 0, [0, 0]));
    let images = PluginImages::new(Box::new(opener.clone()));
    for event in rig.until_running() {
        assert!(images.apply(&event).is_empty());
    }
    assert_eq!(opener.asked(), [("second".to_owned(), 160)]);
    let image = rig.manager.plugins("p")[0].image_descriptors[0].clone();
    assert_eq!((image.mmf_name.as_str(), image.width), ("second", 6));
    assert_eq!(image.name, "Canvas");
}

#[test]
fn notifications_are_passed_on_with_the_key_of_the_host() {
    let rig = rig();
    let mut host = rig.start("p");
    host.notify("OnPluginError", json!(["p", "broken"]));
    let seen = rig.until(|event| matches!(event, HostEvent::Notification { .. }));
    assert!(matches!(
        seen.last(),
        Some(HostEvent::Notification { key, notification: Notification::PluginError { .. } })
            if key == "p"
    ));
}

#[test]
fn a_launch_that_fails_is_tried_again() {
    let rig = rig();
    rig.launcher.fail_next(1);
    rig.manager.add(spec("p"), true).unwrap();
    rig.until_state(|state| matches!(state, HostState::Restarting { .. }));
    rig.serve("p");
}

#[test]
fn an_initialization_that_fails_is_tried_again() {
    let rig = rig();
    rig.manager.add(spec("p"), true).unwrap();
    let mut host = rig.next_host();
    let call = host.request().unwrap();
    host.fail(&call, "no IPlugin in the DLL");
    rig.until_state(|state| {
        matches!(state, HostState::Restarting { reason, .. } if reason.contains("no IPlugin"))
    });
    assert!(host.wait_exit(PATIENCE));
    rig.serve("p");
}

#[test]
fn a_slow_initialization_is_told_and_waited_for() {
    // Observed, tools/oracle/plugin-limits: the limit of the original ends nothing.
    let mut short = timings();
    short.initialize = Duration::from_millis(100);
    let rig = rig_with(short);
    rig.manager.add(spec("p"), true).unwrap();
    let mut host = rig.next_host();
    let call = host.request().unwrap();
    rig.until_state(|state| *state == HostState::StartingSlowly);
    assert!(!host.was_killed());
    host.notify("OnPluginsLoaded", json!([plugins("p"), containers("p")]));
    host.reply(&call, plugins("p"));
    rig.until_running();
}

#[test]
fn a_host_that_ends_while_initializing_is_noticed_with_its_pipe_open() {
    let mut long = timings();
    long.initialize = Duration::from_secs(60);
    let rig = rig_with(long);
    rig.manager.add(spec("p"), true).unwrap();
    let mut host = rig.next_host();
    host.request().unwrap();
    host.exit_leaving_the_pipe_open();
    rig.until_state(|state| matches!(state, HostState::Restarting { .. }));
}

#[test]
fn values_that_arrive_before_the_answer_follow_the_loaded_plugins() {
    // PluginHostConnection.cs:310-410: the proxies exist from OnPluginsLoaded on.
    let rig = rig();
    rig.manager.add(spec("p"), true).unwrap();
    let mut host = rig.next_host();
    let call = host.request().unwrap();
    host.notify("OnPluginsLoaded", json!([plugins("p"), containers("p")]));
    let update = json!([{"PluginId": "p", "Updates": [{"ContainerId": "values",
        "EntryId": "load", "Type": "sensor", "SensorValue": {"Value": 80}}]}]);
    host.notify("OnSensorUpdate", json!([update]));
    host.reply(&call, plugins("p"));
    let mut seen = rig.until_running();
    seen.extend(rig.events.recv_timeout(PATIENCE));
    let loaded = seen
        .iter()
        .position(|event| matches!(event, HostEvent::Loaded { .. }));
    let updated = seen.iter().position(|event| {
        matches!(
            event,
            HostEvent::Notification {
                notification: Notification::SensorUpdate(_),
                ..
            }
        )
    });
    assert!(loaded.unwrap() < updated.unwrap(), "{seen:?}");
}
