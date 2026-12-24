//! What the tests of the single instance share.

#![allow(dead_code, clippy::unwrap_used, clippy::panic)]

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use ip_platform::{Answer, Claim, Instance, claim_within, record_process};
use ip_store::DataDir;

/// Long enough for anything that should happen.
pub const SOON: Duration = Duration::from_secs(10);
/// How long nothing has to happen, and how long a start waits for one that will not answer.
pub const QUIET: Duration = Duration::from_millis(600);

/// A data folder of its own that is never created, removed with what lies beside it.
pub struct Data(pub PathBuf);

impl Data {
    pub fn new(test: &str) -> Self {
        let name = format!("ip-platform-{}-{test}", std::process::id());
        let root = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    pub fn folder(&self) -> PathBuf {
        self.0.join("data")
    }

    /// The file beside the data folder with the number of the process that holds it.
    pub fn number(&self) -> PathBuf {
        self.0.join("data.pid")
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// As the program does once its data folder is open.
pub fn record(data: &Data) {
    record_process(&DataDir::new(data.folder())).unwrap();
}

pub fn first(data: &Data) -> Instance {
    match claim_within(&data.folder(), QUIET).unwrap() {
        Claim::First(instance) => {
            record(data);
            instance
        }
        Claim::Running { .. } => panic!("taken"),
    }
}

/// A start that finds the program running: what it is told, within `wait`.
pub fn second(data: &Data, wait: Duration) -> (Answer, Option<u32>) {
    match claim_within(&data.folder(), wait).unwrap() {
        Claim::First(_) => panic!("free"),
        Claim::Running { answer, process } => (answer, process),
    }
}

pub fn listen(instance: &mut Instance) -> Receiver<()> {
    let (sender, receiver) = channel();
    instance.on_show(move || sender.send(()).is_ok()).unwrap();
    receiver
}
