//! Stopping the server.

#![allow(clippy::unwrap_used)]

mod common;

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use common::{Client, Jpeg, Source, frame, start, start_with};
use ip_web::{Limits, StopOutcome};

const GET: &[u8] = b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
const IMAGE: &[u8] = b"GET /0/image?format=jpg HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";

/// A source with one profile whose picture takes this long to be given.
fn slow(delay_ms: u64) -> Arc<Source> {
    let source = Source::with(&[("A", 4, 2)]);
    source.show(0, frame(4, 2, 1));
    source.delay_ms.store(delay_ms, Ordering::SeqCst);
    source
}

/// Waits until a thread of the server is inside `frame`.
fn wait_until_asked(source: &Source) {
    let started = Instant::now();
    while source.asked.load(Ordering::SeqCst) == 0 {
        assert!(started.elapsed() < Duration::from_secs(5));
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn requests_waiting_for_a_picture_ask_nothing_more_once_stopped() {
    let source = slow(500);
    let jpeg = Jpeg::default();
    let server = start_with(&source, jpeg.clone(), Limits::default());
    let mut clients: Vec<Client> = (0..10)
        .map(|_| Client::connect(server.local_addr()))
        .collect();
    for client in &mut clients {
        client.send(IMAGE);
    }
    wait_until_asked(&source);
    thread::sleep(Duration::from_millis(100));
    let started = Instant::now();
    assert_eq!(server.stop(), StopOutcome::Stopped);
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(source.asked.load(Ordering::SeqCst), 1);
    assert_eq!(jpeg.encoded.load(Ordering::SeqCst), 0);
    // Stopped means that the server has let go of the source.
    assert_eq!(Arc::strong_count(&source), 1);
}

#[test]
fn a_call_that_outlasts_the_grace_is_left_behind_by_stop_and_by_drop() {
    assert_eq!(Limits::default().stop_grace, Duration::from_secs(5));
    let limits = Limits {
        stop_grace: Duration::from_millis(200),
        ..Limits::default()
    };
    for by_drop in [false, true] {
        let source = slow(3000);
        let server = start_with(&source, Jpeg::default(), limits);
        let address = server.local_addr();
        let mut client = Client::connect(address);
        client.send(IMAGE);
        wait_until_asked(&source);
        let started = Instant::now();
        if by_drop {
            drop(server);
        } else {
            assert_eq!(server.stop(), StopOutcome::Abandoned);
        }
        assert!(started.elapsed() < Duration::from_millis(1500));
        assert!(client.closed());
        TcpListener::bind(address).unwrap();
    }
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
    assert_eq!(server.stop(), StopOutcome::Stopped);
    assert!(started.elapsed() < Duration::from_secs(3));
    assert!(idle.closed() && half.closed());
    let refused = TcpStream::connect(address).map_err(|error| error.kind());
    assert_eq!(refused.unwrap_err(), ErrorKind::ConnectionRefused);
    TcpListener::bind(address).unwrap();
}

/// One picture asked on a connection of its own; the server may be gone.
fn ask(address: SocketAddr) {
    let Ok(mut stream) = TcpStream::connect_timeout(&address, Duration::from_millis(200)) else {
        return;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
    let _ =
        stream.write_all(b"GET /0/image HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    let _ = stream.read_to_end(&mut Vec::new());
}

/// Clients still arriving must neither delay the stop nor keep the source held.
/// Nearest test: `stop_frees_the_port_and_cuts_open_connections`, where nobody arrives
/// during the stop.
#[test]
fn clients_arriving_during_a_stop_do_not_make_it_a_failure() {
    let source = slow(0);
    for cycle in 0..100 {
        let server = start(&source);
        let address = server.local_addr();
        let done = AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                while !done.load(Ordering::SeqCst) {
                    ask(address);
                }
            });
            thread::sleep(Duration::from_millis(2));
            let outcome = server.stop();
            let holders = Arc::strong_count(&source);
            done.store(true, Ordering::SeqCst);
            let wanted = (StopOutcome::Stopped, 1);
            assert_eq!((outcome, holders), wanted, "cycle {cycle}");
        });
    }
}

#[test]
fn dropping_the_server_stops_it() {
    let server = start(&Source::with(&[]));
    let address = server.local_addr();
    drop(server);
    assert!(TcpStream::connect(address).is_err());
}
