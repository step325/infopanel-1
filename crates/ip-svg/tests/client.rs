//! What the client does with a helper that misbehaves. The fake helpers are shell
//! scripts, written before any of them runs: a file still open for writing somewhere in
//! the process cannot be started.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::{SQUARE, assert_draws_again, document};
use ip_svg::{Reader, Request, may_pass};

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

fn script(name: &str, body: &str) -> PathBuf {
    let file = folder().join(format!("fake-{name}"));
    fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    file
}

/// A header for a box of 2 by 1, and its eight bytes.
const GOOD: &str = "printf 'ok 2 1 2 1 0 0 0 0\\n12345678'";

/// Name, script, what the reason must say and whether the same file may be drawn another
/// time, for a picture asked at 2 by 1.
const CASES: [(&str, &str, &str, bool); 16] = [
    (
        "huge",
        "printf 'ok 2 1 999999 999999 0 0 0 0\\n'",
        "invalid",
        false,
    ),
    (
        "other-size",
        "printf 'ok 2 1 1 2 0 0 0 0\\n12345678'",
        "invalid",
        false,
    ),
    (
        "other-width",
        "printf 'ok 2 1 3 1 0 0 0 0\\n123456789012'",
        "invalid",
        false,
    ),
    (
        "margins",
        "printf 'ok 2 1 2 1 4294967295 0 0 0\\n'",
        "invalid",
        false,
    ),
    (
        "wide-margin",
        "printf 'ok 2 1 2 1 3 0 0 0\\n'",
        "invalid",
        false,
    ),
    (
        "empty-with-size",
        "printf 'ok 0 0 2 1 0 0 0 0\\n12345678'",
        "invalid",
        false,
    ),
    (
        "fewer",
        "printf 'ok 2 1 2 1 0 0 0 0\\n1234567'",
        "invalid",
        false,
    ),
    (
        "more",
        "printf 'ok 2 1 2 1 0 0 0 0\\n123456789'",
        "invalid",
        false,
    ),
    ("fields", "printf 'ok 2 1 2 1\\n12345678'", "invalid", false),
    ("nonsense", "printf 'hello\\n'", "invalid", false),
    ("endless-line", "exec cat /dev/zero", "invalid", false),
    ("open-line", "printf 'ok 2 1'", "invalid", false),
    (
        "reported",
        "printf 'error no such luck\\n'",
        "no such luck",
        false,
    ),
    // Killed from outside, as by a system short of memory.
    ("killed", "kill -9 $$", "crashed", true),
    // How the helper ends on a file that takes more than it has.
    ("aborted", "kill -ABRT $$", "crashed", false),
    ("own-time", "exit 3", "timed out", true),
];

#[test]
fn a_helper_that_misbehaves_only_costs_the_picture() {
    let cases: Vec<_> = CASES
        .iter()
        .map(|&(name, body, expected, passes)| (name, script(name, body), expected, passes))
        .collect();
    let good = script("good", GOOD);
    let status = script("status", &format!("{GOOD}; exit 1"));
    let pid = folder().join("silent.pid");
    let silent = format!("echo $$ > '{}'\nexec sleep 30", pid.display());
    let silent = script("silent", &silent);
    let asked = Request::Size(2, 1);

    let picture = Reader::new(good).draw(b"<svg/>", asked).unwrap();
    assert_eq!((picture.natural, picture.size), ((2, 1), (2, 1)));
    assert_eq!(picture.pixels, b"12345678");
    #[cfg(target_os = "linux")]
    let before = common::peak();
    for (name, program, expected, passes) in cases {
        let reason = Reader::new(program).draw(b"<svg/>", asked);
        let reason = reason.err().unwrap_or_default();
        assert!(reason.contains(expected), "{name}: {reason}");
        assert_eq!(may_pass(&reason), passes, "{name}: {reason}");
    }
    // What a header declares is not allocated before it is found to be what was asked.
    #[cfg(target_os = "linux")]
    assert!(common::peak() - before < 16 * 1024);
    let reason = Reader::new(status).draw(b"<svg/>", asked).unwrap_err();
    assert!(reason.contains("crashed"), "{reason}");

    // It reads nothing either, so more than a pipe holds must not block the client.
    let large = vec![b' '; 4 * 1024 * 1024];
    let reader = Reader::new(silent).with_limit(Duration::from_millis(300));
    let started = Instant::now();
    let reason = reader.draw(&large, asked).err().unwrap_or_default();
    assert!(
        reason.contains("timed out") && may_pass(&reason),
        "{reason}"
    );
    assert!(started.elapsed() < Duration::from_secs(10));
    // Killed and collected: not even a zombie is left.
    let number = fs::read_to_string(pid).unwrap();
    let process = Path::new("/proc").join(number.trim());
    assert!(!process.exists() || cfg!(not(target_os = "linux")));

    let reason = Reader::new(folder().join("absent")).draw(b"<svg/>", asked);
    let reason = reason.err().unwrap_or_default();
    assert!(
        reason.contains("not found") && may_pass(&reason),
        "{reason}"
    );
    assert_draws_again();
}

/// A natural size is asked for without one, so the answer must be that of the natural
/// size it declares.
#[test]
fn a_natural_answer_must_be_the_size_it_declares() {
    let liar = script("liar", "printf 'ok 9999 9999 2 1 0 0 0 0\\n12345678'");
    let reason = Reader::new(liar).draw(b"<svg/>", Request::Natural);
    assert!(reason.unwrap_err().contains("invalid"));
}

#[test]
fn a_file_over_the_limit_is_refused() {
    let mut bytes = document(SQUARE).into_bytes();
    bytes.resize(ip_svg::LARGEST + 1, b' ');
    let reason = common::reader().draw(&bytes, Request::Natural).unwrap_err();
    assert!(reason.contains("too large"), "{reason}");
    assert_draws_again();
}
