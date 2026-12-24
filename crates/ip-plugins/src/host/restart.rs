//! The time limits of a host and how often a failing one is started again.

use std::time::Duration;

/// The limits of the restarts. The original restarts for ever a host that starts and then
/// falls, and gives up at once one that does not start (`PluginProcessManager.cs:42-57`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestartPolicy {
    /// Restarts after which the plugin is given up.
    pub max_restarts: u32,
    /// Wait before the first restart; each following one doubles it.
    pub first_delay: Duration,
    /// A host that stayed loaded at least this long forgets its earlier failures.
    pub healthy_after: Duration,
}

impl Default for RestartPolicy {
    fn default() -> Self {
        Self {
            max_restarts: 3,
            first_delay: Duration::from_secs(2),
            healthy_after: Duration::from_secs(60),
        }
    }
}

/// The restarts made since the last healthy run. Counting from the healthy run, and not
/// inside a sliding window, also stops a host whose every start takes half a minute to fail.
#[derive(Debug)]
pub struct Restarts {
    policy: RestartPolicy,
    made: u32,
}

impl Restarts {
    /// No failure yet.
    pub fn new(policy: RestartPolicy) -> Self {
        Self { policy, made: 0 }
    }

    /// A host that stayed loaded for `healthy` has failed: how long to wait before the next
    /// one, or `None` to give up.
    pub fn after_run(&mut self, healthy: Duration) -> Option<Duration> {
        if healthy >= self.policy.healthy_after {
            self.made = 0;
        }
        if self.made >= self.policy.max_restarts {
            return None;
        }
        let factor = 2_u32.saturating_pow(self.made);
        self.made += 1;
        Some(self.policy.first_delay.saturating_mul(factor))
    }
}

/// Every wait of the manager. All of them but `initialize` end locally, whatever the host
/// does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timings {
    /// For the host to connect to its pipe.
    pub connect: Duration,
    /// Without the answer to `InitializeAsync` for this long, the start is told to be slow
    /// ([`HostState::StartingSlowly`](super::HostState)); it is waited for as long as the
    /// host lives, as in the original.
    pub initialize: Duration,
    /// For `OnPluginsLoaded` after that answer.
    pub loaded: Duration,
    /// For the answer to an action or to a setting.
    pub call: Duration,
    /// For the answer to `ShutdownAsync`, or for the pipe to close: the host updates and
    /// closes its plugins before either. Unlike the original, which puts 5 s on it and
    /// waits to the end all the same (observed, `tools/oracle/plugin-limits`), the host is
    /// killed past this, so it is as long as the limit to connect. Closing the program
    /// still waits only 2 s for all the hosts together.
    pub shutdown: Duration,
    /// For the process to end after that, before it is killed.
    pub exit: Duration,
    /// How often a quiet host is checked for having ended.
    pub poll: Duration,
    /// The restarts.
    pub restart: RestartPolicy,
}

impl Default for Timings {
    fn default() -> Self {
        let seconds = Duration::from_secs;
        Self {
            connect: seconds(30),
            initialize: seconds(30),
            loaded: seconds(10),
            call: seconds(10),
            shutdown: seconds(30),
            exit: seconds(5),
            poll: Duration::from_millis(250),
            restart: RestartPolicy::default(),
        }
    }
}
