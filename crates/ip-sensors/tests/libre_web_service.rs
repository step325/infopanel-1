//! The thread that reads an external LibreHardwareMonitor and keeps the store up to date.

#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "common/web.rs"]
mod samples;
#[path = "common/web_server.rs"]
mod server;
#[path = "common/web_service.rs"]
mod support;

use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use ip_sensors::libre::web::{WebError, WebState};
use samples::CURRENT;
use server::FakeServer;
use support::{PATIENCE, at, count, started, until};

fn connected(status: &ip_sensors::libre::web::WebStatus) -> bool {
    matches!(status.state, WebState::Connected { .. })
}

#[test]
fn the_sensors_reach_the_store_from_the_data_json_of_the_server() {
    let server = FakeServer::start(|_| Some((200, CURRENT.to_owned())));

    let (service, store) = started(at(server.port));
    until(&service, connected);

    assert_eq!(count(&store), 10);
    let version = Some("0.9.7".to_owned());
    assert_eq!(service.status().state, WebState::Connected { version });
    assert_eq!(service.status().last_error, None);
    assert_eq!(service.catalog().unwrap().generation, 1);
    let request = server.requests()[0].to_lowercase();
    assert!(
        request.starts_with("get /data.json http/1.1\r\n"),
        "{request}"
    );
    // LibreHardwareMonitor would compress for a client that asks.
    assert!(!request.contains("accept-encoding"), "{request}");
    assert!(!request.contains("authorization"), "{request}");
}

#[test]
fn the_catalog_changes_only_when_the_list_does() {
    let calls = Arc::new(AtomicUsize::new(0));
    let renamed = CURRENT.replace("Fan #1", "Pump");
    let counted = Arc::clone(&calls);
    let server = FakeServer::start(move |_| {
        let first = counted.fetch_add(1, Ordering::SeqCst) < 5;
        Some((
            200,
            if first {
                CURRENT.to_owned()
            } else {
                renamed.clone()
            },
        ))
    });

    let (service, _store) = started(at(server.port));
    until(&service, |_| calls.load(Ordering::SeqCst) > 10);

    let catalog = service.catalog().unwrap();
    assert_eq!(catalog.generation, 2);
    assert_eq!(&*catalog.sensors[0].name, "Pump");
}

#[test]
fn a_closed_port_is_reported_and_tried_again_until_the_program_opens() {
    let free = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let (service, store) = started(at(port));
    until(&service, |s| s.state == WebState::Unavailable);
    let error = service.status().last_error.unwrap();
    assert!(matches!(error, WebError::Unreachable(_)), "{error:?}");
    assert!(error.to_string().contains("Remote Web Server"), "{error}");
    assert_eq!(count(&store), 0);

    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
    let _server = FakeServer::on(listener, |_| Some((200, CURRENT.to_owned())));
    until(&service, connected);

    assert_eq!(count(&store), 10);
    assert_eq!(service.status().last_error, None);
}

#[test]
fn sensors_disappear_when_the_server_does() {
    let server = FakeServer::start(|_| Some((200, CURRENT.to_owned())));
    let (service, store) = started(at(server.port));
    until(&service, connected);

    drop(server);
    until(&service, |s| s.state == WebState::Unavailable);

    assert_eq!(count(&store), 0);
    assert_eq!(service.catalog(), None);
}

#[test]
fn a_refusal_a_redirect_and_another_page_are_told_apart() {
    for (status, body, expected) in [
        (404, "", WebError::Status(404)),
        (302, "", WebError::Status(302)),
        (401, "", WebError::Unauthorized { sent: false }),
    ] {
        let server = FakeServer::start(move |_| Some((status, body.to_owned())));

        let (service, _store) = started(at(server.port));
        until(&service, |s| s.last_error.is_some());

        assert_eq!(service.status().last_error, Some(expected));
        assert!(
            server
                .requests()
                .iter()
                .all(|r| r.starts_with("GET /data.json "))
        );
    }
    let server = FakeServer::start(|_| Some((200, "<html></html>".to_owned())));
    let (service, _store) = started(at(server.port));
    until(&service, |s| {
        matches!(s.last_error, Some(WebError::Format(_)))
    });
}

#[test]
fn a_server_that_does_not_answer_times_out_and_does_not_delay_the_stop() {
    let server = FakeServer::start(|_| None);
    let (service, store) = started(at(server.port));
    until(&service, |s| s.last_error == Some(WebError::Timeout));

    let asked = Instant::now();
    service.stop(PATIENCE).unwrap();

    assert!(asked.elapsed() < PATIENCE);
    assert_eq!(count(&store), 0);
}

#[test]
fn stopping_removes_the_sensors() {
    let server = FakeServer::start(|_| Some((200, CURRENT.to_owned())));
    let (service, store) = started(at(server.port));
    until(&service, connected);

    service.stop(PATIENCE).unwrap();

    assert_eq!(count(&store), 0);
}
