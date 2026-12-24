//! A plugin host in memory: the launcher the tests give to [`crate::HostManager`], here and
//! in the crates that use it.

mod host;
mod pipe;
mod process;

use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

pub use host::{FakeHost, FakeRequest};

use crate::{HostLauncher, Launched};
use process::{FakeProcess, Life};

/// Memory every fake process reports.
pub const FAKE_MEMORY: u64 = 40 * 1024 * 1024;

/// Longest a fake host waits for a call, so that a wrong test does not hang.
const PATIENCE: Duration = Duration::from_secs(5);

/// Launches hosts that are driven through the [`FakeHost`]s it hands out.
pub struct FakeLauncher {
    hosts: Sender<FakeHost>,
    failing: AtomicU32,
    launched: AtomicU32,
    delay_millis: AtomicU64,
}

impl FakeLauncher {
    /// The launcher and the hosts it will have launched.
    pub fn new() -> (Self, Receiver<FakeHost>) {
        let (hosts, launched) = channel();
        let launcher = Self {
            hosts,
            failing: AtomicU32::new(0),
            launched: AtomicU32::new(0),
            delay_millis: AtomicU64::new(0),
        };
        (launcher, launched)
    }

    /// The next `count` launches fail.
    pub fn fail_next(&self, count: u32) {
        self.failing.store(count, Ordering::SeqCst);
    }

    /// Every later host takes `delay` to connect.
    pub fn delay_launches(&self, delay: Duration) {
        let millis = u64::try_from(delay.as_millis()).unwrap_or(u64::MAX);
        self.delay_millis.store(millis, Ordering::SeqCst);
    }
}

impl HostLauncher for FakeLauncher {
    fn launch(&self, dll: &Path, _limit: Duration) -> io::Result<Launched> {
        let taken = |count: u32| count.checked_sub(1);
        let order = Ordering::SeqCst;
        if self.failing.try_update(order, order, taken).is_ok() {
            return Err(io::Error::other("the fake launch was told to fail"));
        }
        thread::sleep(Duration::from_millis(self.delay_millis.load(order)));
        let (to_app, from_host) = pipe::one_way(None);
        let (to_host, from_app) = pipe::one_way(Some(PATIENCE));
        let life = Life::default();
        life.change(|state| state.pipe = Some(to_app));
        let pid = 1 + self.launched.fetch_add(1, order);
        let host = FakeHost::new(dll.to_owned(), from_app, life.clone());
        // Nobody left to drive it: the host is dropped, which is a crash.
        let _ = self.hosts.send(host);
        Ok(Launched {
            reader: Box::new(from_host),
            writer: Box::new(to_host),
            process: Box::new(FakeProcess { life, pid }),
        })
    }

    fn memory_bytes(&self, _pid: u32) -> Option<u64> {
        Some(FAKE_MEMORY)
    }
}
