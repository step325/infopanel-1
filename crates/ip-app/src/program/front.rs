//! The program in front, looked at as often as `ForegroundAppMonitor.cs:20` does, for
//! the profiles bound to a program.

use std::time::Instant;

use ip_platform::POLL_INTERVAL;

use crate::shell::Shell;

/// What was last seen in front.
#[derive(Debug, Default)]
pub(super) struct Front {
    name: Option<String>,
    read: Option<Instant>,
}

impl Front {
    /// The program in front, read again once the last reading is old; nothing is read
    /// and nothing is kept while no profile asks for it.
    pub(super) fn watch(&mut self, wanted: bool, now: Instant, shell: &dyn Shell) -> Option<&str> {
        if !wanted {
            *self = Self::default();
        } else if self
            .read
            .is_none_or(|read| now.duration_since(read) >= POLL_INTERVAL)
        {
            self.name = shell.foreground_process();
            self.read = Some(now);
        }
        self.name.as_deref()
    }
}
