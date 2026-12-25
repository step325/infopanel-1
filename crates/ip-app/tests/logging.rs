//! The log files: one a day and a new one at the size limit, the newest kept.

#![allow(clippy::unwrap_used)]

mod common;

use std::fs;
use std::io::{self, Write};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use common::Scratch;
use ip_app::logging::{Level, Limits, Log};
use ip_dotnet::{DateTimeValue, DayOfWeek};

fn time(day: u8) -> DateTimeValue {
    DateTimeValue {
        year: 2026,
        month: 12,
        day,
        hour: 9,
        minute: 5,
        second: 7,
        ticks: 1_230_000,
        day_of_week: DayOfWeek::Thursday,
        offset_minutes: -90,
    }
}

fn names(scratch: &Scratch) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(scratch.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

fn log(scratch: &Scratch, limits: Limits, day: &Arc<Mutex<u8>>) -> Log {
    let day = day.clone();
    Log::to_folder(scratch.path(), limits).with_clock(move || time(*day.lock().unwrap()))
}

/// The format of `App.xaml.cs:108`, which the Logs page of the original reads.
#[test]
fn a_line_has_the_shape_of_the_original_deduced() {
    let scratch = Scratch::new();
    let day = Arc::new(Mutex::new(24));
    log(&scratch, Limits::default(), &day).warning("startup", "two\nlines");
    let text = fs::read_to_string(scratch.path().join("infopanel-20261224.log")).unwrap();
    assert!(
        text.starts_with("2026-12-24 09:05:07.123 -01:30 [WRN] ["),
        "{text}"
    );
    assert!(text.ends_with("] - [startup] two\nlines\n"), "{text}");
}

#[test]
fn a_full_file_and_a_new_day_start_new_files_and_old_ones_go() {
    let scratch = Scratch::new();
    let day = Arc::new(Mutex::new(24));
    let limits = Limits {
        max_bytes: 150,
        files: 3,
    };
    let log = log(&scratch, limits, &day);
    for number in 0..4 {
        log.info("test", &format!("line {number} {}", "x".repeat(60)));
    }
    let first_day = [
        "infopanel-20261224_001.log",
        "infopanel-20261224_002.log",
        "infopanel-20261224_003.log",
    ];
    assert_eq!(names(&scratch), first_day);
    *day.lock().unwrap() = 25;
    log.info("test", "next day");
    let kept = [first_day[1], first_day[2], "infopanel-20261225.log"];
    assert_eq!(names(&scratch), kept);
}

#[test]
fn a_new_run_goes_on_in_the_latest_file_of_the_day() {
    let scratch = Scratch::new();
    let day = Arc::new(Mutex::new(24));
    let limits = Limits {
        max_bytes: 1000,
        files: 3,
    };
    log(&scratch, limits, &day).info("test", "first run");
    log(&scratch, limits, &day).error("test", "second run");
    assert_eq!(names(&scratch), ["infopanel-20261224.log"]);
    let text = fs::read_to_string(scratch.path().join("infopanel-20261224.log")).unwrap();
    assert!(
        text.contains("first run") && text.contains("[ERR]"),
        "{text}"
    );
}

#[test]
fn a_folder_that_cannot_be_made_does_not_stop_the_program() {
    let scratch = Scratch::new();
    let file = scratch.path().join("taken");
    fs::write(&file, b"").unwrap();
    Log::to_folder(&file, Limits::default()).info("test", "nowhere");
    Log::silent().info("test", "nowhere");
}

/// Takes nothing until its sender is dropped, as the console of Windows while some of
/// its text is selected (deduced, not observed).
struct Frozen(Receiver<()>);

impl Write for Frozen {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let _ = self.0.recv();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A console that is gone, as after the program has left it: every write fails.
struct Gone;

impl Write for Gone {
    fn write(&mut self, _bytes: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::BrokenPipe))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_console_that_refuses_every_line_loses_none_of_the_file() {
    let scratch = Scratch::new();
    let log = Log::to_folder(scratch.path(), Limits::default()).echoing_into(Level::Info, Gone);
    log.info("test", "one");
    log.settle(Duration::from_secs(1));
    log.info("test", "two");
    log.settle(Duration::from_secs(1));
    assert_eq!(common::logged(scratch.path()).lines().count(), 2);
}

#[test]
fn a_console_that_takes_nothing_does_not_stop_who_writes() {
    let scratch = Scratch::new();
    let (release, frozen) = channel();
    let log =
        Log::to_folder(scratch.path(), Limits::default()).echoing_into(Level::Info, Frozen(frozen));
    let (done, finished) = channel();
    thread::spawn(move || {
        // More lines than are kept waiting for the console.
        for number in 0..3000 {
            log.info("test", &format!("line {number}"));
        }
        log.settle(Duration::from_millis(100));
        done.send(()).unwrap();
    });
    let finished = finished.recv_timeout(Duration::from_secs(20));
    finished.expect("the writer waits for the console");
    drop(release);
    assert_eq!(common::logged(scratch.path()).lines().count(), 3000);
}
