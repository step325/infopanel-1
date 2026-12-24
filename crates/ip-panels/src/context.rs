//! The clock, the stop request and the time left to say goodbye.

use std::time::Duration;

use ip_transport::{Clock, StopSignal, Timeout};

/// The C# gives 2000 ms to each of the writes of its exit sequences.
pub(crate) const EXIT_BUDGET: Duration = Duration::from_millis(3000);

/// What a running panel needs besides its devices.
#[derive(Clone, Copy)]
pub struct RunContext<'a> {
    /// Time source of every wait.
    pub clock: &'a dyn Clock,
    /// Raised to stop the panel.
    pub stop: &'a StopSignal,
    /// Longest time an exit sequence may take.
    pub exit_budget: Duration,
}

impl<'a> RunContext<'a> {
    /// A context with three seconds for the exit sequences.
    #[must_use]
    pub fn new(clock: &'a dyn Clock, stop: &'a StopSignal) -> Self {
        Self {
            clock,
            stop,
            exit_budget: EXIT_BUDGET,
        }
    }

    /// The budget of an exit sequence that starts now.
    #[must_use]
    pub fn farewell(&self) -> ExitBudget<'a> {
        ExitBudget::new(self.clock, self.exit_budget)
    }

    /// Waits for `duration`; false if the stop ended the wait.
    #[must_use]
    pub fn wait(&self, duration: Duration) -> bool {
        self.clock.wait(duration, self.stop)
    }
}

/// A limit on the whole exit sequence, shared by its writes.
#[derive(Clone, Copy)]
pub struct ExitBudget<'a> {
    clock: &'a dyn Clock,
    deadline: Duration,
}

impl<'a> ExitBudget<'a> {
    /// A budget of `duration` from now.
    #[must_use]
    pub fn new(clock: &'a dyn Clock, duration: Duration) -> Self {
        let deadline = clock.now().saturating_add(duration);
        Self { clock, deadline }
    }

    /// The clock the budget runs on.
    #[cfg(any(
        feature = "lianli",
        feature = "ms9132",
        feature = "thermaltake",
        feature = "turing-serial",
        feature = "turing-usb"
    ))]
    pub(crate) fn clock(&self) -> &'a dyn Clock {
        self.clock
    }

    /// The deadline of the next operation, at most `longest`; none once the
    /// budget is spent.
    #[must_use]
    pub fn timeout(&self, longest: Timeout) -> Option<Timeout> {
        let left = self.deadline.checked_sub(self.clock.now())?;
        let left = u32::try_from(left.as_millis()).unwrap_or(u32::MAX);
        (left > 0).then(|| longest.min(Timeout::from_millis(left)))
    }
}
