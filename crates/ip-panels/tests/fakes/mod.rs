//! A scripted driver and picture source that write one journal, on the fake
//! clock.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "helpers of the tests, one of which plays a broken renderer"
)]
#![allow(dead_code, unused_imports, reason = "each test file uses its own part")]

mod driver;
mod feed;

use std::sync::{Arc, Mutex};

use ip_panels::{LifecyclePolicy, PanelJob, RunContext, run_panel};
use ip_transport::{Clock, FakeClock, StopSignal};

pub use driver::{FakeDriver, Plan, unplugged};
pub use feed::{ScriptFeed, Step, picture};

/// What happened, with the millisecond of the fake clock.
#[derive(Clone, Default)]
pub struct Journal {
    pub clock: FakeClock,
    lines: Arc<Mutex<Vec<String>>>,
}

impl Journal {
    /// An empty journal dated by `clock`.
    pub fn on(clock: FakeClock) -> Self {
        Self {
            clock,
            lines: Arc::default(),
        }
    }

    pub fn note(&self, what: impl std::fmt::Display) {
        let at = self.clock.now().as_millis();
        self.lines.lock().unwrap().push(format!("{at} {what}"));
    }

    pub fn lines(&self) -> Vec<String> {
        self.lines.lock().unwrap().clone()
    }
}

/// Runs the lifecycle until the script stops it; returns the journal.
pub fn run(journal: &Journal, plan: Plan, steps: Vec<Step>) -> Vec<String> {
    run_with(journal, plan, steps, &LifecyclePolicy::default())
}

/// [`run`] with the waits of `policy`.
pub fn run_with(
    journal: &Journal,
    plan: Plan,
    steps: Vec<Step>,
    policy: &LifecyclePolicy,
) -> Vec<String> {
    let stop = StopSignal::new();
    let mut driver = FakeDriver::new(journal.clone(), plan);
    let mut feed = ScriptFeed::new(journal.clone(), stop.clone(), steps);
    let mut observer = journal.clone();
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut observer,
    };
    let context = RunContext::new(&journal.clock, &stop);
    run_panel(job, policy, context);
    journal.lines()
}
