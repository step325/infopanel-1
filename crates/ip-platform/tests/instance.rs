//! One program per data folder. Runs on Linux (lock file) and, under Wine or on Windows,
//! against the named events.

#![allow(clippy::unwrap_used, clippy::panic)]

mod claim;

use std::path::PathBuf;

use claim::{Data, QUIET, SOON, first, listen, second};
use ip_platform::{Answer, instance_name};

#[test]
fn a_second_start_asks_the_first_to_show_itself_and_every_time() {
    let data = Data::new("ask");
    let mut running = first(&data);
    assert!(!running.listening());
    let shown = listen(&mut running);
    assert!(running.listening());
    assert!(shown.recv_timeout(QUIET).is_err(), "nobody asked yet");
    for _ in 0..2 {
        let answered = (Answer::Shown, Some(std::process::id()));
        assert_eq!(second(&data, SOON), answered);
        shown
            .try_recv()
            .expect("shown before the second is told so");
    }
    assert!(shown.recv_timeout(QUIET).is_err(), "one request, one call");
}

#[test]
fn a_request_made_while_the_first_is_still_starting_is_not_lost() {
    let data = Data::new("early");
    let mut running = first(&data);
    assert_eq!(second(&data, QUIET).0, Answer::Silent);
    listen(&mut running).recv_timeout(SOON).unwrap();
}

#[test]
fn the_first_to_come_after_the_program_ended_is_the_first_again() {
    let data = Data::new("again");
    let mut running = first(&data);
    let shown = listen(&mut running);
    drop(running);
    assert!(shown.recv_timeout(SOON).is_err(), "the listener is gone");
    first(&data);
}

#[test]
fn a_request_nobody_answered_is_not_left_for_the_next_run() {
    let data = Data::new("stale");
    let running = first(&data);
    assert_eq!(second(&data, QUIET).0, Answer::Silent);
    drop(running);
    let mut running = first(&data);
    assert!(
        listen(&mut running).recv_timeout(QUIET).is_err(),
        "a request of the run before"
    );
}

#[test]
fn the_data_folder_is_not_touched_so_the_first_run_can_still_copy_into_it() {
    let data = Data::new("untouched");
    let _running = first(&data);
    second(&data, QUIET);
    assert!(!data.folder().exists());
}

#[test]
fn the_name_depends_on_the_data_folder_alone() {
    let a = instance_name(&PathBuf::from("/x/infopanel-rs"));
    assert_eq!(a, instance_name(&PathBuf::from("/x/infopanel-rs/")));
    assert_ne!(a, instance_name(&PathBuf::from("/y/infopanel-rs")));
    assert!(a.starts_with("infopanel-rs-"), "{a}");
    assert!(!a.contains(['/', '\\']), "{a}");
}
