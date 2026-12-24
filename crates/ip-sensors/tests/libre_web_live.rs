//! The HttpListener of .NET serving what `tools/oracle/libre-web` writes: run by hand.
//!
//! `IP_LHM_WEB_ORACLE=<dir>/libre-web.dll cargo test -p ip-sensors --test libre_web_live
//! -- --ignored`. On Linux this is the managed HttpListener, which reads Basic credentials
//! as UTF-8 where the one of Windows reads Latin-1: only ASCII ones can be tried here.

#![allow(clippy::unwrap_used, clippy::panic)]

#[path = "common/web_service.rs"]
mod support;

use std::env;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::process::{Command, Stdio};

use ip_sensors::libre::web::{WebError, WebState};
use support::{at, count, started, until};

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

#[test]
#[ignore = "needs the built oracle in IP_LHM_WEB_ORACLE"]
fn a_real_http_listener_accepts_the_client_and_its_credentials() {
    let assembly = env::var("IP_LHM_WEB_ORACLE").unwrap();
    for password in ["s3cret", "open sesame:x", ""] {
        let port = free_port();
        let user = if password.is_empty() { "" } else { "admin" };
        let mut server = Command::new("dotnet")
            .args([&assembly, "--serve", &port.to_string(), user, password])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut ready = String::new();
        let out = server.stdout.take().unwrap();
        BufReader::new(out).read_line(&mut ready).unwrap();
        assert_eq!(ready.trim(), "ready");

        if !user.is_empty() {
            let (service, _store) = started(at(port));
            let refused = Some(WebError::Unauthorized { sent: false });
            until(&service, |s| s.last_error == refused);
        }
        let source = match user {
            "" => at(port),
            _ => at(port).with_credentials(user, password).unwrap(),
        };
        let (service, store) = started(source);
        until(&service, |s| matches!(s.state, WebState::Connected { .. }));
        assert_eq!(count(&store), 10);

        drop(server.stdin.take());
        server.wait().unwrap();
    }
}
