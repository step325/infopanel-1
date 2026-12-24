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

use common::{SQUARE, assert_reads_again, document};
use ip_svg::Reader;

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

fn script(name: &str, body: &str) -> PathBuf {
    let file = folder().join(format!("fake-{name}"));
    fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    file
}

/// Name, script and what the reason must say.
const CASES: [(&str, &str, &str); 10] = [
    (
        "length",
        "printf 'ok 1 1 1 1 999999999999\\n<svg/>'",
        "invalid answer",
    ),
    ("longer", "printf 'ok 1 1 1 1 1\\n<svg/>'", "invalid answer"),
    (
        "binary",
        "printf 'ok 1 1 1 1 2\\n\\377\\376'",
        "invalid answer",
    ),
    ("nonsense", "printf 'hello\\n'", "invalid answer"),
    ("endless-line", "exec cat /dev/zero", "invalid answer"),
    ("open-line", "printf 'ok 1 1'", "invalid answer"),
    ("reported", "printf 'error no such luck\\n'", "no such luck"),
    ("crash", "kill -9 $$", "crashed"),
    (
        "status",
        "printf 'ok 1 1 1 1 6\\n<svg/>'; exit 1",
        "crashed",
    ),
    ("own-time", "exit 3", "timed out"),
];

#[test]
fn a_helper_that_misbehaves_only_costs_the_picture() {
    let cases: Vec<_> = CASES
        .iter()
        .map(|&(name, body, expected)| (name, script(name, body), expected))
        .collect();
    let pid = folder().join("silent.pid");
    let silent = format!("echo $$ > '{}'\nexec sleep 30", pid.display());
    let silent = script("silent", &silent);

    for (name, program, expected) in cases {
        let reason = Reader::new(program).read(document(SQUARE).as_bytes());
        let reason = reason.err().unwrap_or_default();
        assert!(reason.contains(expected), "{name}: {reason}");
    }

    // It reads nothing either, so more than a pipe holds must not block the client.
    let large = vec![b' '; 4 * 1024 * 1024];
    let reader = Reader::new(silent).with_limit(Duration::from_millis(300));
    let started = Instant::now();
    let reason = reader.read(&large).err().unwrap_or_default();
    assert!(reason.contains("timed out"), "{reason}");
    assert!(started.elapsed() < Duration::from_secs(5));
    // Killed and collected: not even a zombie is left.
    let number = fs::read_to_string(pid).unwrap();
    let process = Path::new("/proc").join(number.trim());
    assert!(!process.exists() || cfg!(not(target_os = "linux")));

    let reason = Reader::new(folder().join("absent")).read(b"<svg/>");
    let reason = reason.err().unwrap_or_default();
    assert!(reason.contains("not found"), "{reason}");
    assert_reads_again();
}
