//! The manager against the real .NET host, built from the original sources by
//! `tools/oracle/plugin-host`, with the plugin of `tools/oracle/plugin-wire`: what is
//! asserted here is observed, not deduced. Ignored by default because it needs both built:
//! `tests/run_all_tests.sh ip-plugins` builds them and runs it. Only the pipe differs from
//! Windows.

#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::panic)]

mod unix_host;

use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ip_plugins::{
    ConfigValue, HostEvent, HostManager, HostProgram, HostSpec, HostState, Notification, Timings,
};
use serde_json::json;
use unix_host::UnixLauncher;

const PATIENCE: Duration = Duration::from_secs(20);

fn built(variable: &str) -> PathBuf {
    let path = std::env::var_os(variable);
    PathBuf::from(path.unwrap_or_else(|| panic!("{variable} is not set")))
}

fn until(events: &Receiver<HostEvent>, wanted: impl Fn(&HostEvent) -> bool) -> Vec<HostEvent> {
    let end = Instant::now() + PATIENCE;
    let mut seen = Vec::new();
    loop {
        let left = end.saturating_duration_since(Instant::now());
        let Ok(event) = events.recv_timeout(left) else {
            panic!("event not seen among {seen:?}");
        };
        let found = wanted(&event);
        seen.push(event);
        if found {
            return seen;
        }
    }
}

fn running(event: &HostEvent) -> bool {
    matches!(
        event,
        HostEvent::State {
            state: HostState::Running,
            ..
        }
    )
}

fn updated(event: &HostEvent, value: f32) -> bool {
    let HostEvent::Notification { notification, .. } = event else {
        return false;
    };
    let Notification::SensorUpdate(batches) = notification else {
        return false;
    };
    let mut updates = batches.iter().flat_map(|batch| &batch.updates);
    updates.any(|u| u.sensor_value.as_ref().is_some_and(|v| v.value == value))
}

fn error_of(event: &HostEvent) -> Option<&str> {
    match event {
        HostEvent::Notification {
            notification: Notification::PluginError { message, .. },
            ..
        } => Some(message),
        _ => None,
    }
}

#[test]
#[ignore = "needs the .NET host and test plugin, see tests/run_all_tests.sh"]
fn the_real_host_is_driven_restarted_and_stopped() {
    let home = std::env::temp_dir().join(format!("ipl-{}", std::process::id()));
    std::fs::create_dir_all(home.join("data")).unwrap();
    let launcher = Arc::new(UnixLauncher {
        program: HostProgram::new("dotnet").arg(built("IP_PLUGIN_HOST")),
        home: home.clone(),
        runs: Mutex::default(),
    });
    let mut timings = Timings::default();
    timings.restart.first_delay = Duration::from_millis(100);
    let (manager, events) = HostManager::new(launcher.clone(), timings);
    let spec = HostSpec::new(built("IP_PLUGIN_DLL"), "wire");
    manager.add(spec, true).unwrap();

    loading(&manager, &events);
    settings_and_actions(&manager, &events);

    launcher.runs.lock().unwrap()[0].crash();
    until(&events, |e| matches!(e, HostEvent::Unloaded { .. }));
    until(&events, running);
    // Saved by the host before it fell, and both calls reach the new one.
    assert_eq!(manager.settings("wire", "wire")[0].value, json!(false));
    manager.invoke_action("wire", "wire", "Change").unwrap();
    until(&events, |e| updated(e, 80.0));

    manager.set_enabled("wire", false).unwrap();
    assert!(manager.stop_all(PATIENCE));
    let runs = launcher.runs.lock().unwrap();
    assert_eq!(runs.len(), 2);
    // Asked to shut down, the host closes the pipe and leaves by itself.
    assert!(!runs[1].killed());
    assert!(runs[1].status().unwrap().success());
    std::fs::remove_dir_all(home).unwrap();
}

fn loading(manager: &HostManager, events: &Receiver<HostEvent>) {
    let seen = until(events, running);
    // The plugin that fails to load is reported before the others are listed.
    let failed = seen.iter().position(|e| error_of(e) == Some("no hardware"));
    let loaded = seen
        .iter()
        .position(|e| matches!(e, HostEvent::Loaded { .. }));
    assert!(failed.unwrap() < loaded.unwrap());
    let HostEvent::Loaded { containers, .. } = &seen[loaded.unwrap()] else {
        return;
    };
    assert!(containers["bare"][0].is_ephemeral_path);
    assert_eq!(containers["wire"][0].entries[0].id, "load");
    let ids: Vec<_> = manager.plugins("wire").into_iter().map(|p| p.id).collect();
    assert_eq!(ids.len(), 2, "{ids:?}");
}

fn settings_and_actions(manager: &HostManager, events: &Receiver<HostEvent>) {
    let count = manager.settings("wire", "wire")[1].clone();
    assert_eq!((count.key.as_str(), &count.value), ("count", &json!(5)));
    let seven = manager.apply_setting("wire", "wire", "count", &count.number(7.4));
    assert_eq!(seven.unwrap()[1].value, json!(7));
    // Turning the flag off changes the count too.
    let off = ConfigValue::Boolean(false);
    let properties = manager.apply_setting("wire", "wire", "flag", &off).unwrap();
    assert_eq!(properties[1].value, json!(0));

    manager.invoke_action("wire", "wire", "Change").unwrap();
    until(events, |e| updated(e, 80.0));
    manager.invoke_action("wire", "wire", "Grow").unwrap();
    until(events, |e| {
        matches!(
            e,
            HostEvent::Notification {
                notification: Notification::ImageResize { .. },
                ..
            }
        )
    });
    let wire = manager.plugins("wire").into_iter().find(|p| p.id == "wire");
    let image = wire.unwrap().image_descriptors[0].clone();
    assert_eq!((image.width, image.name.as_str()), (6, "Canvas °"));
    manager.invoke_action("wire", "wire", "Fail").unwrap();
    until(events, |e| {
        error_of(e) == Some("Action 'Fail' failed: boom °")
    });
}
