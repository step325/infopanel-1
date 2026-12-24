//! The plugin host processes: one per plugin folder, watched and started again a limited
//! number of times.
//!
//! [`HostManager`] is the only way in: actions, settings and consumption go through it, so
//! after a restart they reach the new connection. The operating system is behind
//! [`HostLauncher`]; the Windows one is in a `cfg(windows)` module, and
//! [`crate::fake`] is the in-memory one.

mod calls;
mod connect;
mod error;
mod event;
mod gate;
mod handshake;
mod launch;
mod manager;
mod restart;
mod serve;
mod session;
mod slot;
mod spec;
mod supervisor;
#[cfg(windows)]
#[allow(unsafe_code)]
pub mod windows;

pub use calls::HostUsage;
pub use error::HostError;
pub use event::{HostEvent, HostState};
pub use launch::{HostLauncher, HostProcess, Launched};
pub use manager::{Ending, HostManager};
pub use restart::{RestartPolicy, Restarts, Timings};
pub use spec::{
    HOST_DATA_VARIABLE, HOST_FILE_NAME, HostProgram, HostSpec, host_settings_folder, pipe_name,
};
