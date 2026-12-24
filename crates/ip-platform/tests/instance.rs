//! One program per data folder. Runs on Linux (lock file) and, under Wine or on Windows,
//! against the named events.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use ip_platform::{Claim, Instance, claim, instance_name};

/// A data folder of its own that is never created, removed with what lies beside it.
struct Data(PathBuf);

impl Data {
    fn new(test: &str) -> Self {
        let name = format!("ip-platform-{}-{test}", std::process::id());
        let root = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn folder(&self) -> PathBuf {
        self.0.join("data")
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn first(data: &Data) -> Instance {
    match claim(&data.folder()).unwrap() {
        Claim::First(instance) => instance,
        Claim::Running { .. } => panic!("taken"),
    }
}

fn second(data: &Data) -> bool {
    match claim(&data.folder()).unwrap() {
        Claim::First(_) => panic!("free"),
        Claim::Running { asked } => asked,
    }
}

fn listen(instance: &mut Instance) -> Receiver<()> {
    let (sender, receiver) = channel();
    instance
        .on_show(move || {
            let _ = sender.send(());
        })
        .unwrap();
    receiver
}

const SOON: Duration = Duration::from_secs(10);
const QUIET: Duration = Duration::from_millis(600);

#[test]
fn a_second_start_asks_the_first_to_show_itself_and_every_time() {
    let data = Data::new("ask");
    let mut running = first(&data);
    let shown = listen(&mut running);
    assert!(shown.recv_timeout(QUIET).is_err(), "nobody asked yet");
    for _ in 0..2 {
        assert!(second(&data));
        shown.recv_timeout(SOON).unwrap();
    }
    assert!(shown.recv_timeout(QUIET).is_err(), "one request, one call");
}

#[test]
fn a_request_made_while_the_first_is_still_starting_is_not_lost() {
    let data = Data::new("early");
    let mut running = first(&data);
    assert!(second(&data));
    listen(&mut running).recv_timeout(SOON).unwrap();
}

#[test]
fn the_first_to_come_after_the_program_ended_is_the_first_again() {
    let data = Data::new("again");
    let mut running = first(&data);
    let shown = listen(&mut running);
    drop(running);
    assert!(shown.recv_timeout(SOON).is_err(), "the listener is gone");
    let mut running = first(&data);
    assert!(
        listen(&mut running).recv_timeout(QUIET).is_err(),
        "nothing left over"
    );
}

#[test]
fn the_data_folder_is_not_touched_so_the_first_run_can_still_copy_into_it() {
    let data = Data::new("untouched");
    let _running = first(&data);
    assert!(second(&data));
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
