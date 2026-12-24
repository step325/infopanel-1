//! A helper that aborts must not leave a core dump behind for every hostile file.

#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used)]

use std::fs;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[test]
fn the_helper_allows_itself_no_core_dump() {
    // It waits for the end of its input, which the test holds open.
    let mut helper = Command::new(env!("CARGO_BIN_EXE_infopanel-svg"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let limits = format!("/proc/{}/limits", helper.id());
    let started = Instant::now();
    let mut found = Vec::new();
    while started.elapsed() < Duration::from_secs(5) {
        let text = fs::read_to_string(&limits).unwrap();
        let line = text
            .lines()
            .find(|line| line.starts_with("Max core file size"));
        found = line
            .unwrap()
            .split_whitespace()
            .skip(4)
            .take(2)
            .map(str::to_owned)
            .collect();
        if found == ["0", "0"] {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    drop(helper.stdin.take());
    helper.wait().unwrap();
    assert_eq!(found, ["0", "0"]);
}
