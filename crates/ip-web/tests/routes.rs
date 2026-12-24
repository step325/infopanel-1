//! Methods, paths and headers, against the table of what ASP.NET Core answered for
//! the original (`data/aspnet-routes.txt`, observed with `tools/oracle/web`).

#![allow(clippy::unwrap_used)]

mod common;

use common::{Source, frame, get, request, start};

/// Where the Rust server answers differently, on purpose.
///
/// One more, a matter of security, that no row of the table can show: the original
/// serves whatever `Host` says, the Rust server only an IP address, `localhost` or a
/// name it was given, against DNS rebinding (`host.rs`).
const DIFFERENT: &[(&str, &str, u16)] = &[
    // The original serves the viewer for any word, and fails on a negative position.
    ("GET", "/2", 404),
    ("GET", "/-1", 404),
    ("GET", "/abc", 404),
    ("GET", "/favicon.ico", 404),
    ("GET", "/-1/image", 404),
    // Digits only: no sign, no percent encoding.
    ("GET", "/+1/image", 404),
    ("GET", "/%30/image", 404),
    // The original has no such parameter and ignores it.
    ("GET", "/0/image?format=xyz", 400),
    // HEAD is answered like GET; the original refuses it.
    ("HEAD", "/", 200),
    ("HEAD", "/0", 200),
    ("HEAD", "/0/image", 200),
    ("HEAD", "/99/image", 404),
    // The scheme of the absolute form in lower case only. Its authority, which the
    // original compares with the Host header, is not looked at: Host is checked alone.
    ("GET", "HTTP://127.0.0.1/0", 404),
    ("GET", "http://other/0", 200),
    ("GET", "http://127.0.0.1/0/image?format=xyz", 400),
    // Paths are taken as written: the original decodes them and resolves dots.
    ("GET", "/0/%69mage", 404),
    ("GET", "/0/../1/image", 404),
    // A word that is no position leads nowhere with any method.
    ("POST", "/abc", 404),
    ("POST", "/-1/image", 404),
];

fn two_profiles() -> std::sync::Arc<Source> {
    let source = Source::with(&[("A", 4, 2), ("B", 4, 2)]);
    source.show(0, frame(4, 2, 10));
    source.show(1, frame(4, 2, 20));
    source
}

#[test]
fn every_observed_request_gets_the_original_status_or_a_listed_one() {
    let server = start(&two_profiles());
    let table = include_str!("data/aspnet-routes.txt");
    let mut rows = 0;
    for line in table.lines().filter(|line| !line.starts_with('#')) {
        let mut words = line.split(' ');
        let (method, path) = (words.next().unwrap(), words.next().unwrap());
        let original: u16 = words.next().unwrap().parse().unwrap();
        let listed = DIFFERENT.iter().find(|d| d.0 == method && d.1 == path);
        let wanted = listed.map_or(original, |d| d.2);
        let answer = request(server.local_addr(), method, path);
        assert_eq!(answer.status, wanted, "{method} {path}");
        rows += 1;
    }
    assert_eq!(rows, 46);
}

#[test]
fn every_answer_forbids_caching_and_names_no_server() {
    let server = start(&two_profiles());
    let requests = [
        ("GET", "/"),
        ("GET", "/0"),
        ("GET", "/0/image"),
        ("GET", "/99/image"),
        ("GET", "/nothing/here"),
        ("POST", "/0"),
        ("GET", "/0/image?format=xyz"),
    ];
    for (method, path) in requests {
        let answer = request(server.local_addr(), method, path);
        let cache = "no-store, no-cache, must-revalidate, max-age=0";
        assert_eq!(answer.header("Cache-Control"), Some(cache), "{path}");
        assert_eq!(answer.header("Pragma"), Some("no-cache"));
        assert_eq!(answer.header("Expires"), Some("-1"));
        assert_eq!(answer.header("Vary"), Some("*"));
        assert_eq!(answer.header("Server"), None);
        let allowed = [
            "cache-control",
            "pragma",
            "expires",
            "vary",
            "content-type",
            "content-length",
            "connection",
            "allow",
        ];
        for (name, _) in &answer.headers {
            assert!(allowed.contains(&name.to_lowercase().as_str()), "{name}");
        }
    }
}

#[test]
fn head_announces_the_length_of_get_and_sends_nothing() {
    let server = start(&two_profiles());
    for path in ["/", "/0", "/0/image"] {
        let full = get(server.local_addr(), path);
        let head = request(server.local_addr(), "HEAD", path);
        assert!(!full.body.is_empty());
        assert!(head.body.is_empty());
        let length = full.body.len().to_string();
        assert_eq!(head.header("Content-Length"), Some(length.as_str()));
        assert_eq!(head.header("Content-Type"), full.header("Content-Type"));
    }
}

#[test]
fn a_refused_method_says_which_are_accepted() {
    let server = start(&two_profiles());
    let answer = request(server.local_addr(), "POST", "/0/image");
    assert_eq!(answer.status, 405);
    assert_eq!(answer.header("Allow"), Some("GET, HEAD"));
}

#[test]
fn no_path_reaches_a_file() {
    let server = start(&two_profiles());
    let paths = [
        "/../Cargo.toml",
        "/0/../../etc/passwd",
        "/..%2f..%2fetc%2fpasswd",
        "/index.html",
        "http://x/../Cargo.toml",
        "http://x/index.html",
        "http:///0",
        "*",
    ];
    for path in paths {
        assert_eq!(get(server.local_addr(), path).status, 404, "{path}");
    }
}
