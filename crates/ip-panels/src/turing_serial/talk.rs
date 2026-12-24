//! The open port and the deadline of each thing said or heard on it. The DLL
//! gives no deadline to the writes of revision A nor to a whole answer.

use std::time::Duration;

use ip_transport::{Clock, SerialTransport, Timeout, TransportError};

use crate::{ExitBudget, PanelError, RunContext};

/// An open port and the deadline of one read or write on it.
pub(super) struct Port {
    pub transport: Box<dyn SerialTransport>,
    pub timeout: Timeout,
    /// Bytes the panel still waits for, at most, of a message cut short:
    /// nothing more is written on this port.
    pub unfinished: Option<usize>,
}

impl Port {
    /// Fails once a message has been cut short.
    pub fn intact(&self) -> Result<(), PanelError> {
        match self.unfinished {
            Some(left) => Err(PanelError::Unfinished(left)),
            None => Ok(()),
        }
    }
}

/// One exchange with the panel. A stop raised while it runs leaves it the time
/// of an exit sequence to start messages; one already begun is finished.
pub(super) struct Talk<'a> {
    pub(super) port: &'a mut Port,
    pub(super) clock: &'a dyn Clock,
    running: Option<RunContext<'a>>,
    budget: Option<ExitBudget<'a>>,
    /// When the stop was first seen.
    stopped: Option<Duration>,
}

impl<'a> Talk<'a> {
    pub fn running(port: &'a mut Port, context: RunContext<'a>) -> Self {
        Self {
            port,
            clock: context.clock,
            running: Some(context),
            budget: None,
            stopped: None,
        }
    }

    /// The exit sequence, within its budget.
    pub fn closing(port: &'a mut Port, budget: ExitBudget<'a>) -> Self {
        Self {
            port,
            clock: budget.clock(),
            running: None,
            budget: Some(budget),
            stopped: None,
        }
    }

    /// The deadline of the next read. For the first write of a message it only
    /// says whether that may start.
    pub(super) fn deadline(&mut self) -> Result<Timeout, PanelError> {
        self.stopping();
        match &self.budget {
            None => Ok(self.port.timeout),
            Some(budget) => budget.timeout(self.port.timeout).ok_or(PanelError::Stopped),
        }
    }

    /// Starts the exit budget when a stop is first seen; returns when that was
    /// once one has been.
    pub(super) fn stopping(&mut self) -> Option<Duration> {
        let context = self.running.filter(|context| context.stop.is_stopped())?;
        self.budget.get_or_insert_with(|| context.farewell());
        let now = self.clock.now();
        Some(*self.stopped.get_or_insert(now))
    }

    /// Sends one message of one write.
    pub fn send(&mut self, data: &[u8]) -> Result<(), PanelError> {
        self.message(&[data])
    }

    /// Up to `wanted` bytes: a silence ends them, and so does `within` for the
    /// whole of them. With `until_nul` they are read one by one and a NUL, not
    /// returned, ends them too.
    pub fn hear(
        &mut self,
        wanted: usize,
        until_nul: bool,
        within: Duration,
    ) -> Result<Vec<u8>, PanelError> {
        let mut heard = vec![0; wanted];
        let mut filled = 0;
        let end = self.clock.now().saturating_add(within);
        while filled < wanted {
            let left = end.saturating_sub(self.clock.now());
            if left.is_zero() {
                break;
            }
            let left = u32::try_from(left.as_millis()).unwrap_or(u32::MAX);
            let timeout = self.deadline()?.min(Timeout::from_millis(left));
            let upto = if until_nul { filled + 1 } else { wanted };
            match self
                .port
                .transport
                .receive(&mut heard[filled..upto], timeout)
            {
                Ok(0) | Err(TransportError::Timeout { .. }) => break,
                Ok(read) => filled += read,
                Err(error) => return Err(error.into()),
            }
            if until_nul && heard[filled - 1] == 0 {
                filled -= 1;
                break;
            }
        }
        heard.truncate(filled);
        Ok(heard)
    }

    /// The longest wait for one read.
    pub fn read_time(&self) -> Duration {
        self.port.timeout.as_duration()
    }
}
