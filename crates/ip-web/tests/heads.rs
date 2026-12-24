//! The limits of the head of a request, against what the original answered
//! (`tools/oracle/web`).

#![allow(clippy::unwrap_used)]

mod common;

use std::net::SocketAddr;

use common::{Client, Source, start};

/// A head whose request line takes `line` bytes and whose header lines take `headers`
/// bytes, CR LF included and the empty line that ends them left out.
fn head(line: usize, headers: usize) -> String {
    let query = "a".repeat(line - "GET /? HTTP/1.1\r\n".len());
    let value = "x".repeat(headers - "Host: 127.0.0.1\r\nCookie: \r\n".len());
    format!("GET /?{query} HTTP/1.1\r\nHost: 127.0.0.1\r\nCookie: {value}\r\n\r\n")
}

/// A request for `/` with this many header lines, `Host` included.
fn lines(headers: usize) -> String {
    let more = "X: 1\r\n".repeat(headers - 1);
    format!("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n{more}\r\n")
}

/// The request after this many empty lines.
fn after_blanks(count: usize, request: &str) -> String {
    format!("{}{request}", "\r\n".repeat(count))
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
    // The last one is deduced: blank lines do not count with the headers either.
    let cases = [
        head(17, 32_768),
        head(8_192, 100),
        head(3_016, 30_012),
        lines(100),
        after_blanks(1, &head(17, 32_768)),
    ];
    for request in cases {
        assert_eq!(status(server.local_addr(), &request), 200);
    }
}

#[test]
fn broken_and_oversized_requests_are_refused() {
    let server = start(&Source::with(&[]));
    // The unfinished ones never end their line or their headers.
    let cases = [
        ("nonsense\r\n\r\n".to_owned(), 400),
        (lines(101), 431),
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

/// Observed: the original measures the request line from its own start.
#[test]
fn observed_blank_lines_ahead_do_not_count_with_the_request_line() {
    let server = start(&Source::with(&[]));
    let cases = [
        (1, 8_192, 200),
        (2, 8_192, 200),
        (1, 8_193, 414),
        (2, 8_193, 414),
        (100, 40, 200),
    ];
    for (blanks, line, wanted) in cases {
        let request = after_blanks(blanks, &head(line, 100));
        let got = status(server.local_addr(), &request);
        assert_eq!(got, wanted, "{blanks} blank lines, line of {line}");
    }
}

/// A deviation: the original skips them without end (observed with 100 000).
#[test]
fn too_many_blank_lines_are_refused_before_any_request() {
    let server = start(&Source::with(&[]));
    let mut client = Client::connect(server.local_addr());
    client.send("\r\n".repeat(600).as_bytes());
    assert_eq!(client.answer(false).unwrap().status, 400);
    assert!(client.closed());
}

/// The bound is in bytes: 512 empty lines are the last taken, one byte more is not.
#[test]
fn blank_lines_are_taken_up_to_their_bound_exactly() {
    let server = start(&Source::with(&[]));
    let request = lines(1);
    let last = after_blanks(512, &request);
    assert_eq!(status(server.local_addr(), &last), 200);
    let first_refused = format!("\n{last}");
    assert_eq!(status(server.local_addr(), &first_refused), 400);
}
