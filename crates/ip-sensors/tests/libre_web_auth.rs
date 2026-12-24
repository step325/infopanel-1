//! A web server of LibreHardwareMonitor with authentication turned on.

#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "common/web.rs"]
mod samples;
#[path = "common/web_server.rs"]
mod server;
#[path = "common/web_service.rs"]
mod support;

use ip_sensors::libre::web::{WebError, WebState};
use samples::{BASIC, CURRENT};
use server::FakeServer;
use support::{at, started, until};

/// Answers 200 only to this `Authorization` value.
fn guarded(expected: String) -> FakeServer {
    FakeServer::start(move |request| {
        let header = format!("authorization: {expected}\r\n").to_lowercase();
        if request.to_lowercase().contains(&header) && request.contains(&expected) {
            Some((200, CURRENT.to_owned()))
        } else {
            Some((401, "401 Unauthorized".to_owned()))
        }
    })
}

#[test]
fn the_credentials_are_sent_as_dot_net_reads_them() {
    for row in BASIC.lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let server = guarded(fields[2].to_owned());
        let source = at(server.port).with_credentials(fields[0], fields[1]);

        let (service, _store) = started(source.unwrap());

        until(&service, |s| matches!(s.state, WebState::Connected { .. }));
    }
}

#[test]
fn missing_and_wrong_credentials_are_told_apart() {
    let server = guarded("Basic nothing".to_owned());
    let wrong = at(server.port).with_credentials("admin", "wrong").unwrap();
    for (source, sent) in [(at(server.port), false), (wrong, true)] {
        let (service, _store) = started(source);

        until(&service, |s| s.last_error.is_some());

        let error = service.status().last_error.unwrap();
        assert_eq!(error, WebError::Unauthorized { sent });
        assert!(
            error.to_string().contains("user name and password"),
            "{error}"
        );
    }
}
