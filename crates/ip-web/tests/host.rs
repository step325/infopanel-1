//! The `Host` header, checked against DNS rebinding: a page of another site, whose name
//! is made to resolve to this computer, must not read the panel. A deviation: the
//! original takes any name.
//!
//! Nearest test: the one of `heads.rs` that this replaces, which served any request
//! whatever its `Host`.

#![allow(clippy::unwrap_used)]

mod common;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use common::{Answer, Client, Jpeg, Source, frame};
use ip_model::WebServerSettings;
use ip_web::{Server, ServerOptions};

fn one_profile() -> Arc<Source> {
    let source = Source::with(&[("A", 4, 2)]);
    source.show(0, frame(4, 2, 10));
    source
}

fn start(source: &Arc<Source>) -> Server {
    let settings = WebServerSettings {
        listen_port: 0,
        ..WebServerSettings::default()
    };
    let options = ServerOptions {
        allowed_hosts: vec!["Panel.Home.Lan".to_owned(), "dotted.lan.".to_owned()],
        ..ServerOptions::default()
    };
    let jpeg = Box::new(Jpeg::default());
    Server::start_with_options(&settings, source.clone(), jpeg, options).unwrap()
}

/// `headers` are whole lines, CR LF included.
fn ask(address: SocketAddr, target: &str, version: &str, headers: &str) -> Answer {
    let mut client = Client::connect(address);
    let request = format!("GET {target} HTTP/{version}\r\n{headers}\r\n");
    client.send(request.as_bytes());
    client.answer(false).unwrap()
}

fn assert_statuses(cases: &[(&str, u16)]) {
    let server = start(&one_profile());
    for &(host, wanted) in cases {
        let line = format!("Host: {host}\r\n");
        let answer = ask(server.local_addr(), "/0/image", "1.1", &line);
        assert_eq!(answer.status, wanted, "Host: {host}");
    }
}

#[test]
fn addresses_localhost_and_allowed_names_are_served() {
    assert_statuses(&[
        ("127.0.0.1", 200),
        ("127.0.0.1:8080", 200),
        ("192.168.1.20:81", 200),
        ("[::1]", 200),
        ("[::1]:80", 200),
        ("localhost", 200),
        ("LOCALHOST", 200),
        ("localhost.", 200),
        ("LocalHost.:65535", 200),
        ("panel.home.lan", 200),
        ("PANEL.HOME.LAN:8080", 200),
        ("panel.home.lan.", 200),
        ("dotted.lan", 200),
        ("Dotted.Lan.:80", 200),
    ]);
}

#[test]
fn other_names_are_forbidden() {
    assert_statuses(&[
        ("evil.example", 403),
        ("evil.example:80", 403),
        ("127.0.0.1.evil.example", 403),
        ("localhost.evil.example", 403),
        ("localhost..", 403),
        ("127.1", 403),
        ("sub.panel.home.lan", 403),
        ("panel.home.lan..", 403),
        ("x", 403),
    ]);
}

#[test]
fn an_empty_or_malformed_host_is_a_bad_request() {
    assert_statuses(&[
        ("", 400),
        (":80", 400),
        ("127.0.0.1:", 400),
        ("127.0.0.1:65536", 400),
        ("127.0.0.1:+80", 400),
        ("127.0.0.1:80:80", 400),
        ("::1", 400),
        ("[::1", 400),
        ("[::1]80", 400),
        ("[127.0.0.1]", 400),
        ("evil example", 400),
        ("evil.example/", 400),
        ("user@127.0.0.1", 400),
        ("127.0.0.1, evil.example", 400),
    ]);
}

#[test]
fn the_number_of_host_headers_depends_on_the_version() {
    let server = start(&one_profile());
    let twice = "Host: 127.0.0.1\r\nHost: 127.0.0.1\r\n";
    let cases = [
        ("1.1", twice, 400),
        ("1.0", twice, 400),
        ("1.1", "", 400),
        ("1.0", "", 200),
        ("1.0", "Host: evil.example\r\n", 403),
    ];
    for (version, headers, wanted) in cases {
        let answer = ask(server.local_addr(), "/", version, headers);
        assert_eq!(answer.status, wanted, "HTTP/{version} {headers:?}");
    }
}

#[test]
fn a_refused_host_gets_a_hint_and_nothing_of_the_source() {
    let source = one_profile();
    let server = start(&source);
    let targets = ["/", "/0", "/0/image", "/0/image?format=jpg", "/nothing"];
    for target in targets {
        for host in ["Host: evil.example\r\n", "Host: \r\n"] {
            let answer = ask(server.local_addr(), target, "1.1", host);
            assert!([400, 403].contains(&answer.status), "{target}");
        }
    }
    let answer = ask(server.local_addr(), "/", "1.1", "Host: evil.example\r\n");
    assert_eq!(answer.status, 403);
    let kind = answer.header("Content-Type");
    assert_eq!(kind, Some("text/plain; charset=utf-8"));
    assert!(answer.text().contains("IP address"));
    assert_eq!(source.listed.load(Ordering::SeqCst), 0);
    assert_eq!(source.asked.load(Ordering::SeqCst), 0);
    assert_eq!(source.rated.load(Ordering::SeqCst), 0);
}

/// The authority of a target in absolute form is what counts for HTTP (RFC 9112,
/// 3.2.2), and the original refuses one that `Host` does not repeat.
#[test]
fn an_absolute_target_must_name_the_host_it_was_sent_to() {
    let source = one_profile();
    let server = start(&source);
    let cases = [
        ("http://127.0.0.1/0/image", "127.0.0.1", 200),
        ("http://LocalHost:80/0/image", "localhost:80", 200),
        ("https://panel.home.lan/0", "PANEL.home.lan", 200),
        ("http://evil.example/0/image", "127.0.0.1", 400),
        ("http://127.0.0.1:81/0/image", "127.0.0.1", 400),
        ("http://127.0.0.1/0/image", "127.0.0.1:80", 400),
        ("http://u@evil.example:x/0", "127.0.0.1", 400),
        ("http://u@127.0.0.1/0", "127.0.0.1", 400),
        ("http://127.0.0.1/0", "evil.example", 403),
    ];
    for (target, host, wanted) in cases {
        let line = format!("Host: {host}\r\n");
        let answer = ask(server.local_addr(), target, "1.1", &line);
        assert_eq!(answer.status, wanted, "{target} with Host: {host}");
    }
    let asked = source.asked.load(Ordering::SeqCst);
    for target in ["http://127.0.0.1/0/image", "http://evil.example/0/image"] {
        let answer = ask(server.local_addr(), target, "1.0", "");
        assert_eq!(answer.status, 400, "HTTP/1.0 {target}");
    }
    assert_eq!(source.asked.load(Ordering::SeqCst), asked);
}
