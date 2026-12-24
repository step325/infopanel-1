//! What a thread left behind by `stop` asks once its call returns: nothing. Nearest
//! tests: those of `stop.rs`, which hold the source only in `frame`.

#![allow(clippy::unwrap_used)]

mod common;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use common::{Client, Jpeg, Source, frame, start_with};
use ip_web::{Limits, StopOutcome};

const GRACE: Duration = Duration::from_millis(100);

fn wait_for(done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < Duration::from_secs(5));
        thread::sleep(Duration::from_millis(5));
    }
}

/// Asks for `target`, and stops the server while the call that `held` sees is held.
fn stop_during(source: &Arc<Source>, jpeg: &Jpeg, target: &str, held: impl Fn() -> bool) {
    let limits = Limits {
        stop_grace: GRACE,
        ..Limits::default()
    };
    let server = start_with(source, jpeg.clone(), limits);
    let mut client = Client::connect(server.local_addr());
    client.send(format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").as_bytes());
    wait_for(held);
    assert_eq!(server.stop(), StopOutcome::Abandoned);
}

#[test]
fn the_rate_is_not_read_for_a_page_stopped_while_listing() {
    let source = Source::with(&[("A", 4, 2)]);
    let gate = source.profiles.lock().unwrap();
    let listed = || source.listed.load(Ordering::SeqCst) == 1;
    stop_during(&source, &Jpeg::default(), "/0", listed);
    drop(gate);
    wait_for(|| Arc::strong_count(&source) == 1);
    assert_eq!(source.rated.load(Ordering::SeqCst), 0);
}

#[test]
fn a_failure_is_not_told_once_stopped() {
    let source = Source::with(&[("A", 4, 2)]);
    source.show(0, frame(4, 2, 1));
    let jpeg = Jpeg::default();
    jpeg.fail.store(true, Ordering::SeqCst);
    let gate = jpeg.gate.lock().unwrap();
    let encoding = || jpeg.encoded.load(Ordering::SeqCst) == 1;
    stop_during(&source, &jpeg, "/0/image?format=jpg", encoding);
    drop(gate);
    wait_for(|| Arc::strong_count(&source) == 1);
    assert!(source.failures.lock().unwrap().is_empty());
}
