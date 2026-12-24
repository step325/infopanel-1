//! What the program writes to the helper.

use std::time::Duration;

use serde::Serialize;

/// Version of the protocol both sides must speak.
pub const PROTOCOL: u32 = 1;

/// Time the helper waits between two updates, as the C# loop does.
pub const UPDATE_INTERVAL: Duration = Duration::from_millis(2000);

/// One line for the helper.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Command {
    /// The first line: opens the computer and starts the updates.
    Start {
        /// [`PROTOCOL`].
        proto: u32,
        /// Whether disks are read (`LibreHardwareMonitorStorage`).
        storage: bool,
        /// Updates between two SMART reads.
        smart_cycles: u32,
        /// Pause between two updates, in milliseconds.
        interval_ms: u64,
    },
    /// Switches the disks on or off without restarting.
    Storage {
        /// Whether disks are read.
        on: bool,
    },
    /// Asks the helper to close the computer and exit.
    Stop,
}

impl Command {
    /// The JSON line, without the newline.
    pub fn to_line(&self) -> String {
        // Numbers, booleans and fixed names: serialization has no way to fail.
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// The settings of `settings.xml` that concern LibreHardwareMonitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LibreSettings {
    /// `LibreHardwareMonitorStorage`.
    pub storage: bool,
    /// `LibreHardwareMonitorStorageInterval`, in seconds, as found in the file.
    pub storage_interval: i32,
}

impl Default for LibreSettings {
    fn default() -> Self {
        Self {
            storage: true,
            storage_interval: 30,
        }
    }
}

impl LibreSettings {
    /// The first line for a helper run with these settings.
    pub fn start_command(&self) -> Command {
        // `Math.Max(1, interval / 2)`: the loop of the C# runs every two seconds.
        let cycles = u32::try_from(self.storage_interval / 2).unwrap_or(0);
        Command::Start {
            proto: PROTOCOL,
            storage: self.storage,
            smart_cycles: cycles.max(1),
            interval_ms: UPDATE_INTERVAL.as_secs() * 1000,
        }
    }
}
