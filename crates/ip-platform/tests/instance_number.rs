//! The number of the process beside the claim: told only while it names a run of this
//! program that was there when it was written. A number of an earlier run may belong to
//! any process by now, and the second start offers to end it. The nearest tests are
//! those of `instance.rs`, which write the number and read it back at once.

#![allow(clippy::unwrap_used, clippy::panic)]

mod claim;

use std::fs::File;
use std::time::{Duration, SystemTime};

use claim::{Data, QUIET, first, second};
use ip_platform::{Answer, forget_process};
use ip_store::DataDir;

/// Puts `number` beside the claim, as written at `when`.
fn left(data: &Data, number: u32, when: SystemTime) {
    std::fs::write(data.number(), number.to_string()).unwrap();
    let file = File::options().write(true).open(data.number()).unwrap();
    file.set_modified(when).unwrap();
}

#[test]
fn a_number_written_before_its_process_started_is_not_told() {
    let data = Data::new("old");
    let _running = first(&data);
    let long_ago = SystemTime::UNIX_EPOCH + Duration::from_secs(86_400);
    // The number of this very program, which was not running then.
    left(&data, std::process::id(), long_ago);
    assert_eq!(second(&data, QUIET), (Answer::Silent, None));
    left(&data, std::process::id(), SystemTime::now());
    let told = (Answer::Silent, Some(std::process::id()));
    assert_eq!(second(&data, QUIET), told);
}

#[test]
fn a_number_that_names_no_run_of_this_program_is_not_told() {
    let data = Data::new("gone");
    let _running = first(&data);
    left(&data, 4_000_000, SystemTime::now());
    assert_eq!(second(&data, QUIET), (Answer::Silent, None));
}

#[cfg(unix)]
#[test]
fn a_number_of_another_program_is_not_told() {
    let data = Data::new("other");
    let _running = first(&data);
    let mut other = std::process::Command::new("sleep")
        .arg("20")
        .spawn()
        .unwrap();
    left(&data, other.id(), SystemTime::now());
    assert_eq!(second(&data, QUIET), (Answer::Silent, None));
    other.kill().unwrap();
    other.wait().unwrap();
}

#[test]
fn the_number_goes_away_when_the_program_ends() {
    let data = Data::new("forgotten");
    let _running = first(&data);
    let dir = DataDir::strict(data.folder());
    assert!(data.number().is_file());
    forget_process(&dir).unwrap();
    assert!(!data.number().exists());
    forget_process(&dir).unwrap();
}
