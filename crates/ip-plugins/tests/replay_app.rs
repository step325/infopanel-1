//! The client writes, byte for byte, what the C# app wrote in the recordings.

#![allow(clippy::unwrap_used)]
#![allow(unused_must_use)] // these tests only look at what is written

mod common;

use common::{ends, recording};
use ip_plugins::ConfigValue;

const TRICKY: &str = "Città °C \"x\" \\ /\n\t\r\u{8}\u{c}\u{1}";

/// Observed: the calls of `Sessions.Everything`, in the same order.
#[test]
fn every_method_of_the_full_session() {
    use ConfigValue::{Boolean, Double, Integer, Null, Text};
    let (client, _dispatcher, sent) = ends(Vec::new());
    client.initialize().unwrap();
    client.invoke_action("wire", "Change").unwrap();
    client.config_properties("wire").unwrap();
    client.config_properties("ghost").unwrap();
    let values = [
        ("flag", Boolean(false)),
        ("count", Integer(7)),
        ("ratio", Double(0.25)),
        ("ratio", Double(2.0)),
        ("title", Text(TRICKY.into())),
        ("mode", Text("b".into())),
        ("title", Null),
        ("count", Double(2.5)),
        ("unknown", Integer(1)),
        ("title", Text("boom".into())),
    ];
    for (key, value) in values {
        client.apply_config("wire", key, &value).unwrap();
    }
    client
        .apply_config("ghost", "flag", &Boolean(true))
        .unwrap();
    for (plugin, action) in [("wire", "Grow"), ("wire", "Fail"), ("wire", "Nope")] {
        client.invoke_action(plugin, action).unwrap();
    }
    client.invoke_action("ghost", "Change").unwrap();
    client.shutdown().unwrap();
    assert_eq!(sent.text().into_bytes(), recording("session.app"));
}

/// Observed.
#[test]
fn start_and_stop() {
    let (client, _dispatcher, sent) = ends(Vec::new());
    client.initialize().unwrap();
    client.shutdown().unwrap();
    assert_eq!(sent.bytes(), recording("app-exe.app"));
}

/// Deduced: Newtonsoft writes a non-finite double as a string, as the host does.
#[test]
fn a_non_finite_number_is_sent_as_text() {
    let (client, _dispatcher, sent) = ends(Vec::new());
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        client
            .apply_config("p", "k", &ConfigValue::Double(value))
            .unwrap();
    }
    let text = sent.text();
    for expected in [r#""k","NaN"]"#, r#""k","Infinity"]"#, r#""k","-Infinity"]"#] {
        assert!(text.contains(expected), "{expected}");
    }
}
