//! Listening, its errors, connections and stopping.

#![allow(clippy::unwrap_used)]

mod common;

use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};

use common::{Client, Jpeg, Source, get, start, start_with};
use ip_frame::RustJpegEncoder;
use ip_model::WebServerSettings;
use ip_web::{Limits, Server, WebError};

fn try_start(ip: &str, port: i32) -> Result<Server, WebError> {
    let settings = WebServerSettings {
        listen_ip: ip.to_owned(),
        listen_port: port,
        ..WebServerSettings::default()
    };
    Server::start(&settings, Source::with(&[]), Box::new(RustJpegEncoder))
}

const GET: &[u8] = b"GET / HTTP/1.1\r\nHost: x\r\n\r\n";

fn short() -> Limits {
    Limits {
        request_timeout: Duration::from_millis(200),
        ..Limits::default()
    }
}

#[test]
fn a_busy_port_is_an_error_of_the_start() {
    let taken = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port();
    let error = try_start("127.0.0.1", port.into()).unwrap_err();
    assert!(matches!(error, WebError::PortInUse(_)), "{error}");
    assert!(error.to_string().contains(&port.to_string()), "{error}");
}

#[test]
fn an_address_that_is_not_of_this_computer_is_an_error_of_the_start() {
    // 192.0.2.0/24 is reserved for documentation.
    let error = try_start("192.0.2.1", 0).unwrap_err();
    assert!(matches!(error, WebError::AddressNotAvailable(_)), "{error}");
}

#[test]
fn settings_that_are_not_an_address_or_a_port_are_refused() {
    // The original would listen on every interface for any other name.
    for ip in ["", "*", "my-pc", "127.0.0.1:80"] {
        let error = try_start(ip, 0).unwrap_err();
        assert!(matches!(error, WebError::InvalidAddress(_)), "{ip}");
    }
    for port in [-1, 65536] {
        let error = try_start("127.0.0.1", port).unwrap_err();
        assert!(matches!(error, WebError::InvalidPort(_)), "{port}");
    }
}

#[test]
fn localhost_is_the_loopback_address_and_nothing_wider() {
    let server = try_start("localhost", 0).unwrap();
    assert_eq!(server.local_addr().ip().to_string(), "127.0.0.1");
}

#[test]
fn one_connection_serves_several_requests() {
    let server = start(&Source::with(&[]));
    let mut client = Client::connect(server.local_addr());
    client.send(GET);
    client.send(GET);
    let first = client.answer(false).unwrap();
    let second = client.answer(false).unwrap();
    assert_eq!((first.status, second.status), (200, 200));
    assert_eq!(first.header("Connection"), None);
    assert_eq!(first.body, second.body);
}

#[test]
fn close_asked_body_sent_or_old_version_close_the_connection() {
    let server = start(&Source::with(&[]));
    let requests: [&[u8]; 4] = [
        b"GET / HTTP/1.1\r\nConnection: Close\r\n\r\n",
        b"GET / HTTP/1.0\r\n\r\n",
        b"POST / HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello",
        b"GET / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
    ];
    for request in requests {
        let mut client = Client::connect(server.local_addr());
        client.send(request);
        let answer = client.answer(false).unwrap();
        assert_eq!(answer.header("Connection"), Some("close"));
        assert!(client.closed());
    }
}

#[test]
fn broken_and_oversized_requests_are_refused() {
    let server = start(&Source::with(&[]));
    let long = format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(20_000));
    let many = format!("GET / HTTP/1.1\r\n{}\r\n", "X: 1\r\n".repeat(100));
    let cases: [(&[u8], u16); 3] = [
        (b"nonsense\r\n\r\n", 400),
        (long.as_bytes(), 431),
        (many.as_bytes(), 431),
    ];
    for (request, status) in cases {
        let mut client = Client::connect(server.local_addr());
        client.send(request);
        assert_eq!(client.answer(false).unwrap().status, status);
        assert!(client.closed());
    }
}

#[test]
fn a_silent_or_unfinished_request_is_dropped_after_the_timeout() {
    let server = start_with(&Source::with(&[]), Jpeg::default(), short());
    for partial in [&b""[..], &b"GET / HTTP/1.1\r\nHost"[..]] {
        let mut client = Client::connect(server.local_addr());
        client.send(partial);
        let started = Instant::now();
        assert!(client.closed());
        assert!(started.elapsed() < Duration::from_secs(5));
    }
}

#[test]
fn connections_beyond_the_limit_are_turned_away() {
    let limits = Limits {
        max_connections: 2,
        ..Limits::default()
    };
    let server = start_with(&Source::with(&[]), Jpeg::default(), limits);
    let mut held: Vec<Client> = (0..2)
        .map(|_| Client::connect(server.local_addr()))
        .collect();
    for client in &mut held {
        client.send(GET);
        assert_eq!(client.answer(false).unwrap().status, 200);
    }
    let mut extra = Client::connect(server.local_addr());
    let refused = extra.answer(false).unwrap();
    assert_eq!(refused.status, 503);
    assert_eq!(refused.header("Connection"), Some("close"));
    drop(held);
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(get(server.local_addr(), "/").status, 200);
}

#[test]
fn stop_frees_the_port_and_cuts_open_connections() {
    let server = start(&Source::with(&[]));
    let address = server.local_addr();
    let mut idle = Client::connect(address);
    idle.send(GET);
    assert!(idle.answer(false).is_some());
    let mut half = Client::connect(address);
    half.send(b"GET / HT");
    let started = Instant::now();
    server.stop();
    assert!(started.elapsed() < Duration::from_secs(3));
    assert!(idle.closed() && half.closed());
    let refused = TcpStream::connect(address).map_err(|error| error.kind());
    assert_eq!(refused.unwrap_err(), ErrorKind::ConnectionRefused);
    TcpListener::bind(address).unwrap();
}

#[test]
fn dropping_the_server_stops_it() {
    let server = start(&Source::with(&[]));
    let address = server.local_addr();
    drop(server);
    assert!(TcpStream::connect(address).is_err());
}
