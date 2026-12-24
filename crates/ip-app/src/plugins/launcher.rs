//! The launcher of the hosts behind the rule of [`Places`], asked before every launch,
//! restarts included.

use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ip_plugins::{HostLauncher, Launched};

use super::places::Places;

pub(super) struct Judged {
    pub(super) inner: Arc<dyn HostLauncher>,
    pub(super) places: Places,
}

impl HostLauncher for Judged {
    fn launch(&self, dll: &Path, limit: Duration) -> io::Result<Launched> {
        self.places.may_run(dll).map_err(io::Error::other)?;
        self.inner.launch(dll, limit)
    }

    fn memory_bytes(&self, pid: u32) -> Option<u64> {
        self.inner.memory_bytes(pid)
    }
}
