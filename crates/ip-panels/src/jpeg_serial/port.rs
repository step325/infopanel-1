//! The open port: what was written last, and nothing after a failed write.

use std::time::Duration;

use ip_transport::{SerialTransport, Timeout};

use super::command::{CLOSE, jl_command};
use crate::message::send_message;
use crate::{ExitBudget, PanelError, RunContext};

/// The write deadline of both C# classes.
const WRITE: Timeout = Timeout::from_millis(5000);
pub(super) const IO: Timeout = Timeout::from_millis(2000);

pub(super) struct Port {
    pub transport: Box<dyn SerialTransport>,
    /// The first failure of a write: nothing more is written.
    broken: Option<PanelError>,
    /// When the last message left.
    written: Duration,
}

impl Port {
    pub fn new(transport: Box<dyn SerialTransport>, now: Duration) -> Self {
        Self {
            transport,
            broken: None,
            written: now,
        }
    }

    pub fn intact(&self) -> Result<(), PanelError> {
        self.broken.clone().map_or(Ok(()), Err)
    }

    /// Whether nothing has been written for `period`.
    pub fn silent_for(&self, period: Duration, now: Duration) -> bool {
        now.saturating_sub(self.written) >= period
    }

    /// Sends one message of one or more writes, finished even across a stop.
    pub fn send(&mut self, writes: &[&[u8]], context: RunContext<'_>) -> Result<(), PanelError> {
        self.intact()?;
        let transport = &mut self.transport;
        let sent = send_message(writes, WRITE, context, |data, timeout| {
            transport.send(data, timeout)
        });
        self.broken = sent.clone().err();
        self.written = context.clock.now();
        sent
    }

    /// The close command of a JL, within what is left of `budget`; nothing after
    /// a failed write.
    pub fn goodbye(&mut self, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        if self.broken.is_some() {
            return Ok(());
        }
        if let Some(timeout) = budget.timeout(WRITE) {
            self.transport.send(&jl_command(CLOSE, &[]), timeout)?;
        }
        Ok(())
    }
}
