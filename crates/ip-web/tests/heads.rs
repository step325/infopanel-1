//! The head of a request: its limits and its `Host`, against what the original
//! answered (`tools/oracle/web`).

#![allow(clippy::unwrap_used)]

mod common;

use std::net::SocketAddr;

use common::{Client, Source, start};

/// A head whose request line takes `line` bytes and whose header lines take `headers`
/// bytes, CR LF included and the empty line that ends them left out.
fn head(line: usize, headers: usize) -> String {
    let query = "a".repeat(line - "GET /? HTTP/1.1\r\n".len());
    let value = "x".repeat(headers - "Cookie: \r\n".len());
    format!("GET /?{query} HTTP/1.1\r\nCookie: {value}\r\n\r\n")
}

fn status(address: SocketAddr, request: &str) -> u16 {
    let mut client = Client::connect(address);
    client.send(request.as_bytes());
    client.answer(false).unwrap().status
}

/// Cookies are not kept apart by port, so a browser sends here those of every other
/// program on the same address.
#[test]
fn a_head_as_large_as_the_original_takes_is_served() {
    let server = start(&Source::with(&[]));
    let many = format!("GET / HTTP/1.1\r\n{}\r\n", "X: 1\r\n".repeat(100));
    // The last one is deduced: a blank line before the request is skipped.
    let cases = [
        head(17, 32_768),
        head(8_192, 100),
        head(3_016, 30_012),
        many,
        format!("\r\n{}", head(17, 32_768)),
    ];
    for request in cases {
        assert_eq!(status(server.local_addr(), &request), 200);
    }
}

#[test]
fn broken_and_oversized_requests_are_refused() {
    let server = start(&Source::with(&[]));
    let many = format!("GET / HTTP/1.1\r\n{}\r\n", "X: 1\r\n".repeat(101));
    // The unfinished ones never end their line or their headers.
    let cases = [
        ("nonsense\r\n\r\n".to_owned(), 400),
        (many, 431),
        (head(17, 32_769), 431),
        (head(17, 40_000), 431),
        (head(8_193, 100), 414),
        (format!("GET /{}", "a".repeat(9_000)), 414),
        (format!("GET / HTTP/1.1\r\nX: {}", "a".repeat(33_000)), 431),
    ];
    for (request, wanted) in cases {
        let mut client = Client::connect(server.local_addr());
        client.send(request.as_bytes());
        assert_eq!(client.answer(false).unwrap().status, wanted);
        assert!(client.closed());
    }
}

/// A deviation: the original answers 400 to HTTP/1.1 without `Host` or with two. The
/// header is not looked at here, since no answer depends on it.
#[test]
fn a_missing_or_repeated_host_is_accepted() {
    let server = start(&Source::with(&[]));
    for host in ["", "Host: x\r\nHost: y\r\n"] {
        let request = format!("GET / HTTP/1.1\r\n{host}\r\n");
        assert_eq!(status(server.local_addr(), &request), 200);
    }
}
