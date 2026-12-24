//! Message framing: `Content-Length` headers, as recorded from StreamJsonRpc.

#![allow(clippy::unwrap_used)]

mod common;

use std::io::Cursor;

use common::recording;
use ip_plugins::Error;
use ip_plugins::framing::{MAX_MESSAGE, read_frame, write_frame};

fn frames(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut reader = Cursor::new(bytes);
    std::iter::from_fn(|| read_frame(&mut reader).unwrap()).collect()
}

/// Observed: splitting each recording and framing the bodies again gives the same bytes.
#[test]
fn every_recording_is_reproduced_byte_for_byte() {
    for name in ["session", "app-exe", "errors"] {
        for side in ["app", "host"] {
            let original = recording(&format!("{name}.{side}"));
            let mut again = Vec::new();
            for body in frames(&original) {
                serde_json::from_slice::<serde_json::Value>(&body).unwrap();
                write_frame(&mut again, &body).unwrap();
            }
            assert_eq!(again, original, "{name}.{side}");
        }
    }
}

#[test]
fn the_length_counts_bytes_not_characters() {
    let mut out = Vec::new();
    write_frame(&mut out, "\"°C\"".as_bytes()).unwrap();
    assert_eq!(out, "Content-Length: 5\r\n\r\n\"°C\"".as_bytes());
}

/// Deduced: the recordings carry no other header.
#[test]
fn other_headers_are_ignored_and_names_have_no_case() {
    let bytes = b"Content-Type: application/json\r\ncontent-length:  2 \r\n\r\n{}";
    assert_eq!(frames(bytes), [b"{}".to_vec()]);
}

fn failure(bytes: &[u8]) -> Error {
    read_frame(&mut Cursor::new(bytes)).unwrap_err()
}

#[test]
fn a_stream_cut_inside_a_message_is_an_error() {
    for cut in [
        "Content-Le",
        "Content-Length: 2\r\n",
        "Content-Length: 5\r\n\r\n{}",
    ] {
        assert!(
            matches!(failure(cut.as_bytes()), Error::Framing(_)),
            "{cut}"
        );
    }
    assert!(read_frame(&mut Cursor::new(b"")).unwrap().is_none());
}

#[test]
fn broken_headers_are_errors() {
    for bad in ["\r\n{}", "Content-Length: two\r\n\r\n{}", "hello\r\n\r\n"] {
        assert!(
            matches!(failure(bad.as_bytes()), Error::Framing(_)),
            "{bad}"
        );
    }
    let endless = vec![b'a'; 100_000];
    assert!(matches!(failure(&endless), Error::Framing(_)));
}

#[test]
fn a_message_over_the_limit_is_refused_before_reading_it() {
    let header = format!("Content-Length: {}\r\n\r\n", MAX_MESSAGE + 1);
    assert!(matches!(failure(header.as_bytes()), Error::TooLarge(n) if n == MAX_MESSAGE + 1));
}
