//! The processes the program starts end with it (12-27). The nearest tests are those of
//! `processes_windows.rs`, which only read the processes that run. Run under Wine.
//!
//! A child of the test is the program; it starts a child of its own and ends. That one
//! writes a number to a file for as long as it lives.

#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use ip_platform::end_children_with_the_program;

const ROLE: &str = "IP_CHILDREN_ROLE";
const BEAT: &str = "IP_CHILDREN_BEAT";
const HERE: &str = "a_process_left_running_ends_with_the_program_that_started_it";
const EVERY: Duration = Duration::from_millis(50);
/// The one that beats ends by itself, so that none is left behind.
const LIFE: Duration = Duration::from_secs(8);

fn me(role: &str, beat: &PathBuf) -> Command {
    let mut command = Command::new(env::current_exe().unwrap());
    command
        .args(["--exact", HERE, "--test-threads=1"])
        .env(ROLE, role)
        .env(BEAT, beat)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command
}

fn beat(file: &PathBuf) {
    let started = Instant::now();
    let mut number = 0_u32;
    while started.elapsed() < LIFE {
        number += 1;
        fs::write(file, number.to_string()).unwrap();
        thread::sleep(EVERY);
    }
}

/// The number written, once one is there.
fn read(file: &PathBuf) -> u32 {
    let started = Instant::now();
    loop {
        let text = fs::read_to_string(file).unwrap_or_default();
        if let Ok(number) = text.parse() {
            return number;
        }
        assert!(started.elapsed() < LIFE, "nothing written");
        thread::sleep(EVERY);
    }
}

/// The program: it starts the one that beats, waits for it to be at work, and ends.
fn program(file: &PathBuf, hold: bool) {
    if hold {
        end_children_with_the_program().unwrap();
    }
    // Never waited for: it is to outlive this process, unless the job ends it.
    drop(me("beat", file).spawn().unwrap());
    read(file);
}

/// Whether what the program started still beats after the program has ended.
fn outlives(role: &str) -> bool {
    let file = env::temp_dir().join(format!("ip-children-{role}-{}", std::process::id()));
    drop(fs::remove_file(&file));
    assert!(me(role, &file).status().unwrap().success());
    thread::sleep(Duration::from_millis(500));
    let before = read(&file);
    thread::sleep(Duration::from_millis(500));
    let after = read(&file);
    // The one that beats ends by itself: wait for it before the file is removed.
    if after != before {
        thread::sleep(LIFE);
    }
    drop(fs::remove_file(&file));
    after != before
}

#[test]
fn a_process_left_running_ends_with_the_program_that_started_it() {
    let file = env::var_os(BEAT).map(PathBuf::from);
    match (env::var(ROLE).as_deref(), file) {
        (Ok("beat"), Some(file)) => beat(&file),
        (Ok("hold"), Some(file)) => program(&file, true),
        (Ok("free"), Some(file)) => program(&file, false),
        _ => {
            // Without the call it lives on: the test sees what it says it sees.
            assert!(outlives("free"));
            assert!(!outlives("hold"));
        }
    }
}
