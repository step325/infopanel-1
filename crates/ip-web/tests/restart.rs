//! Stopping and starting again, with no connection to help the stop.
//!
//! Nearest test: `stop_frees_the_port_and_cuts_open_connections` in `stop.rs`, which
//! has clients connected and an address that stays.

#![allow(clippy::unwrap_used)]

mod common;

use std::net::TcpListener;
use std::process::Command;
use std::time::{Duration, Instant};

use common::{Jpeg, Source, start};
use ip_model::WebServerSettings;
use ip_web::{Server, StopOutcome};

const QUICK: Duration = Duration::from_millis(500);

fn assert_quick_stop(server: Server) {
    let started = Instant::now();
    assert_eq!(server.stop(), StopOutcome::Stopped);
    assert!(started.elapsed() < QUICK, "{:?}", started.elapsed());
}

fn start_at(ip: &str, port: u16) -> Server {
    let settings = WebServerSettings {
        listen_ip: ip.to_owned(),
        listen_port: i32::from(port),
        ..WebServerSettings::default()
    };
    let jpeg = Box::new(Jpeg::default());
    Server::start(&settings, Source::with(&[]), jpeg).unwrap()
}

#[test]
fn a_server_nobody_connected_to_stops_at_once_and_frees_the_port() {
    let server = start(&Source::with(&[]));
    let address = server.local_addr();
    assert_quick_stop(server);
    TcpListener::bind(address).unwrap();
}

#[test]
fn it_starts_again_on_the_same_port_twenty_times() {
    let server = start(&Source::with(&[]));
    let port = server.local_addr().port();
    assert_quick_stop(server);
    for _ in 0..20 {
        assert_quick_stop(start_at("127.0.0.1", port));
    }
}

fn ip(arguments: &str) {
    let status = Command::new("ip").args(arguments.split(' ')).status();
    assert!(status.unwrap().success(), "ip {arguments}");
}

/// The network goes away under the server. It needs a network of its own, where
/// addresses can be taken away without any privilege:
/// `unshare -rn cargo test -p ip-web --test restart -- --ignored`
#[test]
#[ignore = "changes the addresses of the network it runs in: use unshare -rn"]
fn a_server_whose_address_has_gone_stops_at_once() {
    const ADDRESS: &str = "10.199.0.1";
    let add = format!("addr add {ADDRESS}/32 dev lo");
    ip("link set lo up");
    ip(&add);
    let server = start_at(ADDRESS, 0);
    let port = server.local_addr().port();
    ip(&format!("addr del {ADDRESS}/32 dev lo"));
    assert_quick_stop(server);
    ip(&add);
    TcpListener::bind((ADDRESS, port)).unwrap();
    assert_quick_stop(start_at(ADDRESS, port));
}
