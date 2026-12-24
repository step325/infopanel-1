//! Behaviour that no recording shows: deduced from the protocol and from the analysis.

#![allow(clippy::unwrap_used)]

mod common;

use std::time::Duration;

use common::{SOON, drain, ends, framed};
use ip_plugins::{Error, Notification};

#[test]
fn no_answer_in_time_and_a_late_answer_is_dropped() {
    let late = framed(&[r#"{"jsonrpc":"2.0","id":2,"result":null}"#]);
    let (client, mut dispatcher, _sent) = ends(late);
    let call = client.invoke_action("p", "m").unwrap();
    assert!(matches!(call.wait(Duration::ZERO), Err(Error::Timeout)));
    drain(&mut dispatcher);
}

#[test]
fn the_end_of_the_stream_fails_what_is_waiting_and_what_comes_after() {
    let (client, mut dispatcher, _sent) = ends(Vec::new());
    let call = client.invoke_action("p", "m").unwrap();
    drain(&mut dispatcher);
    assert!(matches!(call.wait(SOON), Err(Error::Closed)));
    assert!(matches!(client.initialize(), Err(Error::Closed)));
}

#[test]
fn dropping_the_dispatcher_closes_the_connection() {
    let (client, dispatcher, _sent) = ends(Vec::new());
    drop(dispatcher);
    assert!(matches!(client.initialize(), Err(Error::Closed)));
}

#[test]
fn a_broken_stream_is_fatal() {
    let (client, mut dispatcher, _sent) = ends(b"nonsense\r\n\r\n".to_vec());
    let call = client.invoke_action("p", "m").unwrap();
    assert!(dispatcher.next_notification().unwrap_err().is_fatal());
    assert!(matches!(call.wait(SOON), Err(Error::Closed)));
}

#[test]
fn a_message_that_cannot_be_decoded_does_not_stop_the_next_ones() {
    let stream = framed(&[
        r#"{"jsonrpc":"2.0","method":"OnSensorUpdate","params":["not a list"]}"#,
        "not json",
        r#"{"jsonrpc":"2.0","method":"OnSomethingNew","params":[1]}"#,
        r#"{"jsonrpc":"2.0","id":99,"result":1}"#,
        r#"{"jsonrpc":"2.0","method":"OnPluginError","params":["p","m"]}"#,
    ]);
    let (_client, mut dispatcher, sent) = ends(stream);
    let mut seen = Vec::new();
    let mut bad = 0;
    dispatcher
        .run(|item| match item {
            Ok(notification) => seen.push(notification),
            Err(error) => bad += usize::from(!error.is_fatal()),
        })
        .unwrap();
    assert_eq!(bad, 2);
    assert!(matches!(&seen[..], [Notification::PluginError { .. }]));
    assert!(sent.bytes().is_empty());
}

#[test]
fn a_request_of_an_unknown_method_is_answered() {
    let stream = framed(&[r#"{"jsonrpc":"2.0","id":"a","method":"Nope","params":[]}"#]);
    let (_client, mut dispatcher, sent) = ends(stream);
    assert!(drain(&mut dispatcher).is_empty());
    let answer =
        r#"{"jsonrpc":"2.0","id":"a","error":{"code":-32601,"message":"Method not found"}}"#;
    assert_eq!(sent.bytes(), framed(&[answer]));
}

#[test]
fn a_callback_sent_as_a_request_is_delivered_and_answered() {
    let request = r#"{"jsonrpc":"2.0","id":7,"method":"OnPluginError","params":["p","m"]}"#;
    let (_client, mut dispatcher, sent) = ends(framed(&[request]));
    assert_eq!(drain(&mut dispatcher).len(), 1);
    assert_eq!(
        sent.bytes(),
        framed(&[r#"{"jsonrpc":"2.0","id":7,"result":null}"#])
    );
}
