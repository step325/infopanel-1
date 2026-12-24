//! The two HTML pages against what the original `WebServerTask` wrote (observed with
//! `tools/oracle/web`, on Linux: line ends on Windows are CRLF, which no browser
//! minds).

#![allow(clippy::unwrap_used)]

mod common;

use std::sync::atomic::Ordering;

use common::{Source, get, start};

/// Name of the second profile given to the oracle: Latin-1 and higher characters.
const ACCENTS: &str = "Caf\u{e9} 100\u{b0} \u{a0}\u{ff} \u{100} \u{2014} \u{1f600}";

/// The only intended change: links without the address, so that they work through a
/// proxy or a host name.
fn expected(golden: &str) -> String {
    golden.replace("href='http://127.0.0.1:18765/", "href='/")
}

#[test]
fn index_without_profiles_is_the_original_page() {
    let server = start(&Source::with(&[]));
    let answer = get(server.local_addr(), "/");
    assert_eq!(answer.status, 200);
    assert_eq!(
        answer.header("Content-Type"),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(answer.text(), include_str!("data/index-empty.html"));
}

#[test]
fn index_lists_every_profile_with_name_neutralized_and_size() {
    let source = Source::with(&[("Main <panel> & 'co' \"x\"", 1920, 480), (ACCENTS, 8, 4)]);
    let server = start(&source);
    let text = get(server.local_addr(), "/").text();
    assert_eq!(text, expected(include_str!("data/index-profiles.html")));
}

#[test]
fn profile_page_is_the_original_file_with_the_rate_read_at_each_request() {
    let original = include_str!("../../../InfoPanel/index.html");
    let source = Source::with(&[("A", 1, 1)]);
    let server = start(&source);
    let answer = get(server.local_addr(), "/0");
    assert_eq!(answer.header("Content-Type"), Some("text/html"));
    assert_eq!(answer.text(), original.replace("{{REFRESH_RATE}}", "66"));
    source.rate.store(200, Ordering::SeqCst);
    let text = get(server.local_addr(), "/0").text();
    assert_eq!(text, original.replace("{{REFRESH_RATE}}", "200"));
}
