//! What the manager needs from the operating system.

use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;

/// A host process. Dropping it kills what is still running.
pub trait HostProcess: Send {
    /// Process id.
    fn id(&self) -> u32;
    /// Waits up to `limit`; `true` once the process has ended.
    fn wait(&mut self, limit: Duration) -> bool;
    /// Ends the process and whatever it started.
    fn kill(&mut self);
}

/// A host that has connected to its pipe.
pub struct Launched {
    /// What the host writes.
    pub reader: Box<dyn Read + Send>,
    /// What the host reads.
    pub writer: Box<dyn Write + Send>,
    /// The process.
    pub process: Box<dyn HostProcess>,
}

/// Starts host processes.
pub trait HostLauncher: Send + Sync {
    /// Creates the pipe, runs a host for `dll` and waits for it to connect, at most
    /// `limit`. Fails at once if the process ends before connecting.
    fn launch(&self, dll: &Path, limit: Duration) -> io::Result<Launched>;

    /// Memory of a running host, as the Plugins page shows it.
    fn memory_bytes(&self, pid: u32) -> Option<u64>;
}
