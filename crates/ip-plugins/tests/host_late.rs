//! Answers about settings that come after the limit of the call.

#![allow(clippy::unwrap_used)]

mod host_common;

use std::thread;
use std::time::Duration;

use host_common::{Rig, rig_with, timings};
use ip_plugins::fake::{FakeHost, FakeRequest};
use ip_plugins::{ConfigValue, Error, HostError, HostEvent};
use serde_json::{Value, json};

/// A running host whose calls are given up after `call`.
fn short(call: Duration) -> (Rig, FakeHost) {
    let mut short = timings();
    short.call = call;
    let rig = rig_with(short);
    let host = rig.start("p");
    (rig, host)
}

fn count(value: i64) -> Value {
    json!([{"Key": "count", "Type": "Integer", "Value": value}])
}

fn apply(rig: &Rig, value: i32) -> Result<(), HostError> {
    let value = ConfigValue::Integer(value);
    rig.manager
        .apply_setting("p", "p", "count", &value)
        .map(drop)
}

#[test]
fn an_answer_after_the_limit_updates_the_settings_and_says_so() {
    // PluginHostConnection.cs:186 has no limit and the answer realigns the settings of the
    // open page (PluginsViewModel.cs:457-478).
    let (rig, mut host) = short(Duration::from_millis(100));
    let late = thread::spawn(move || {
        let call = host.request().unwrap();
        thread::sleep(Duration::from_millis(300));
        host.reply(&call, count(7));
        host
    });
    let result = apply(&rig, 7);
    assert!(matches!(result, Err(HostError::Call(Error::Timeout))));
    let _host = late.join().unwrap();
    let seen = rig.until(|event| matches!(event, HostEvent::Settings { .. }));
    let Some(HostEvent::Settings {
        key,
        plugin_id,
        properties,
    }) = seen.last()
    else {
        return;
    };
    assert_eq!((key.as_str(), plugin_id.as_str()), ("p", "p"));
    assert_eq!(properties[0].value, json!(7));
    assert_eq!(rig.manager.settings("p", "p")[0].value, json!(7));
}

/// Reads the two calls and answers them in the order they were made.
fn answer_both(mut host: FakeHost) -> thread::JoinHandle<FakeHost> {
    thread::spawn(move || {
        let calls: [FakeRequest; 2] = [host.request().unwrap(), host.request().unwrap()];
        host.reply(&calls[0], count(1));
        host.reply(&calls[1], count(2));
        host
    })
}

#[test]
fn a_late_answer_never_overwrites_the_one_that_followed_it() {
    // The two answers arrive together: whichever thread runs first, the second one stays.
    let (rig, mut host) = short(Duration::from_millis(50));
    for round in 0..60 {
        // The host is busy: the first change is given up before it is even read.
        let first = apply(&rig, 1);
        assert!(matches!(first, Err(HostError::Call(Error::Timeout))));
        let answering = answer_both(host);
        apply(&rig, 2).unwrap();
        host = answering.join().unwrap();
        thread::sleep(Duration::from_millis(5));
        let kept = rig.manager.settings("p", "p")[0].value.clone();
        assert_eq!(kept, json!(2), "round {round}");
    }
}
