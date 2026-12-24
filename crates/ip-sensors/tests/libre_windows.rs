//! The helper on Windows, played by `cmd.exe`: pipes, kill, and the job object.
//!
//! Runs on Windows, or under Wine with `cargo xwin test --target x86_64-pc-windows-msvc`.

#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use std::{env, fs, process};

use ip_sensors::libre::{HelperCommand, LibreService, LibreSettings, Timings};
use ip_sensors::{BlockKey, SensorStore};

const PATIENCE: Duration = Duration::from_secs(20);

/// The script sends the recorded lines and then starts a child of its own, which writes a
/// marker a few seconds later unless the job object ends it first.
const SCRIPT: &str = "@echo off\r\n\
    type \"%~dp0lines.jsonl\"\r\n\
    cmd /c \"ping -n 6 127.0.0.1 >nul & echo late > %~dp0marker.txt\"\r\n";

#[test]
fn a_stopped_helper_takes_its_children_with_it() {
    let dir = env::temp_dir().join(format!("ip-libre-{}", process::id()));
    fs::create_dir_all(&dir).unwrap();
    let lines = include_str!("data/libre_protocol.jsonl");
    fs::write(dir.join("lines.jsonl"), lines).unwrap();
    fs::write(dir.join("helper.cmd"), SCRIPT).unwrap();
    let command = HelperCommand::new("cmd")
        .arg("/c")
        .arg(dir.join("helper.cmd"));
    let store = Arc::new(SensorStore::new());
    let timings = Timings {
        grace: Duration::from_millis(500),
        ..Timings::default()
    };
    let settings = LibreSettings::default();
    let service = LibreService::start_with(command, settings, Arc::clone(&store), timings).unwrap();
    let start = Instant::now();
    while store.snapshot().block(&BlockKey::Libre).count() != 2 {
        assert!(start.elapsed() < PATIENCE, "{:?}", service.status());
        thread::sleep(Duration::from_millis(20));
    }

    service.stop(PATIENCE).unwrap();
    thread::sleep(Duration::from_secs(8));

    assert_eq!(store.snapshot().block(&BlockKey::Libre).count(), 0);
    assert!(!dir.join("marker.txt").exists(), "the grandchild survived");
    let _ = fs::remove_dir_all(&dir);
}
