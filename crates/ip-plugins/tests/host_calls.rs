//! Actions, settings and consumption, always through the manager and never a stored
//! connection.

#![allow(clippy::unwrap_used)]

mod host_common;

use std::thread;
use std::time::{Duration, Instant};

use host_common::{PATIENCE, rig, rig_with, spec, timings};
use ip_plugins::fake::{FAKE_MEMORY, FakeHost};
use ip_plugins::{ConfigValue, Error, HostError};
use serde_json::{Value, json};

/// Answers the next call with `result`, on another thread.
fn answering(mut host: FakeHost, result: Value) -> thread::JoinHandle<(FakeHost, String, Value)> {
    thread::spawn(move || {
        let call = host.request().unwrap();
        host.reply(&call, result);
        (host, call.method, call.params)
    })
}

#[test]
fn after_a_restart_actions_and_settings_reach_the_new_host() {
    let rig = rig();
    let mut first = rig.start("p");
    first.exit();
    let second = rig.serve("p");

    let answer = answering(second, Value::Null);
    rig.manager.invoke_action("p", "p", "Start").unwrap();
    let (second, method, params) = answer.join().unwrap();
    assert_eq!(method, "InvokeActionAsync");
    assert_eq!(params, json!(["p", "Start"]));

    let answer = answering(
        second,
        json!([{"Key": "count", "Type": "Integer", "Value": 7}]),
    );
    let value = ConfigValue::Integer(7);
    let properties = rig
        .manager
        .apply_setting("p", "p", "count", &value)
        .unwrap();
    let (_second, method, params) = answer.join().unwrap();
    assert_eq!(
        (method.as_str(), params),
        ("ApplyConfigAsync", json!(["p", "count", 7]))
    );
    assert_eq!(properties[0].value, json!(7));
    assert_eq!(rig.manager.settings("p", "p")[0].value, json!(7));
}

#[test]
fn settings_start_from_what_the_host_said_when_loading() {
    let rig = rig();
    let _host = rig.start("p");
    assert_eq!(rig.manager.settings("p", "p")[0].value, json!(5));
    assert!(rig.manager.settings("p", "ghost").is_empty());
}

#[test]
fn an_empty_answer_means_the_plugin_cannot_be_configured() {
    let rig = rig();
    let host = rig.start("p");
    let answer = answering(host, json!([]));
    let result = rig
        .manager
        .apply_setting("p", "p", "count", &ConfigValue::Integer(1));
    assert!(matches!(result, Err(HostError::NotConfigurable(_))));
    assert_eq!(rig.manager.settings("p", "p").len(), 1);
    answer.join().unwrap();
}

#[test]
fn a_host_that_is_not_running_is_told_apart_from_an_unknown_one() {
    let rig = rig();
    rig.manager.add(spec("p"), false).unwrap();
    let off = rig.manager.invoke_action("p", "p", "Start");
    assert!(matches!(off, Err(HostError::NotRunning(_))));
    let unknown = rig.manager.invoke_action("q", "p", "Start");
    assert!(matches!(unknown, Err(HostError::UnknownHost(_))));
}

#[test]
fn a_hot_key_finds_the_plugin_ignoring_the_case_of_its_id_but_not_of_the_action() {
    // PluginMonitor.cs:442-471.
    let rig = rig();
    let host = rig.start("infopanel-stopwatch");
    let wrong = rig.manager.invoke_hotkey("infopanel-stopwatch", "start");
    assert!(matches!(wrong, Err(HostError::NoAction { .. })));
    let answer = answering(host, Value::Null);
    rig.manager
        .invoke_hotkey("InfoPanel-Stopwatch", "Start")
        .unwrap();
    let (_host, _method, params) = answer.join().unwrap();
    assert_eq!(params, json!(["infopanel-stopwatch", "Start"]));
}

#[test]
fn consumption_is_the_processor_of_the_host_and_the_memory_of_its_process() {
    let rig = rig();
    let mut host = rig.start("p");
    let sample = json!([{"PluginId": "p", "UpdateTimeMilliseconds": 12, "CpuPercent": 3.5}]);
    host.notify("OnPerformanceUpdate", json!([sample]));
    rig.until(|event| matches!(event, ip_plugins::HostEvent::Notification { .. }));
    let usage = rig.manager.usage("p").unwrap();
    assert_eq!(usage.cpu_percent, 3.5);
    assert_eq!(usage.memory_bytes, Some(FAKE_MEMORY));
    assert_eq!(usage.update_times, [("p".to_owned(), 12)]);
    assert!(rig.manager.usage("q").is_none());
}

#[test]
fn an_answer_after_the_limit_still_updates_the_settings() {
    // PluginHostConnection.cs:186 has no limit and the answer realigns the settings.
    let mut short = timings();
    short.call = Duration::from_millis(100);
    let rig = rig_with(short);
    let mut host = rig.start("p");
    let late = thread::spawn(move || {
        let call = host.request().unwrap();
        thread::sleep(Duration::from_millis(300));
        host.reply(
            &call,
            json!([{"Key": "count", "Type": "Integer", "Value": 7}]),
        );
        host
    });
    let result = rig
        .manager
        .apply_setting("p", "p", "count", &ConfigValue::Integer(7));
    assert!(matches!(result, Err(HostError::Call(Error::Timeout))));
    let _host = late.join().unwrap();
    let end = Instant::now() + PATIENCE;
    while rig.manager.settings("p", "p")[0].value != json!(7) {
        assert!(Instant::now() < end, "the late answer was dropped");
        thread::sleep(Duration::from_millis(10));
    }
}
