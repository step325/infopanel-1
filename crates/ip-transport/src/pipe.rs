//! The bulk transfers over one endpoint: deadlines, short writes and the rest of
//! an answer longer than the buffer of its read.

use std::collections::VecDeque;
use std::time::Duration;

use crate::{Timeout, TransportError};

/// The longest a cancelled transfer is waited for.
const CANCELLING: Duration = Duration::from_secs(1);

/// Why a transfer did not end well.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// Cancelled, as at the deadline.
    Cancelled,
    /// The endpoint is halted.
    Stall,
    /// The device is gone.
    Disconnected,
    /// Anything else.
    Other(String),
}

/// A transfer that has ended.
#[derive(Debug)]
pub struct Finished {
    /// How it ended.
    pub status: Result<(), Fault>,
    /// Bytes moved, also by a transfer that failed.
    pub actual: usize,
    /// Bytes received; empty for a write.
    pub data: Vec<u8>,
}

/// One endpoint of one direction, with at most one transfer under way.
pub trait Pipe {
    /// Largest packet of the endpoint.
    fn max_packet_size(&self) -> usize;
    /// Starts a write.
    fn submit_out(&mut self, data: &[u8]);
    /// Starts a read of `length` bytes, a multiple of the packet size.
    fn submit_in(&mut self, length: usize);
    /// Waits for the transfer under way; none if it is still going.
    fn wait(&mut self, timeout: Duration) -> Option<Finished>;
    /// Asks the system to give the transfer up.
    fn cancel(&mut self);
}

/// The transfer under way, cancelled once the deadline passes.
fn complete(pipe: &mut dyn Pipe, timeout: Timeout) -> Result<Finished, TransportError> {
    if let Some(finished) = pipe.wait(timeout.as_duration()) {
        return Ok(finished);
    }
    pipe.cancel();
    let lost = || TransportError::System("a cancelled transfer did not return".to_owned());
    pipe.wait(CANCELLING).ok_or_else(lost)
}

fn failure(fault: Fault, actual: usize) -> TransportError {
    match fault {
        Fault::Cancelled => TransportError::Timeout {
            transferred: actual,
        },
        Fault::Stall => TransportError::Stalled,
        Fault::Disconnected => TransportError::Disconnected,
        Fault::Other(reason) => TransportError::System(reason),
    }
}

/// Writes all of `data` in one transfer; an empty one is a zero-length packet.
pub fn send(pipe: &mut dyn Pipe, data: &[u8], timeout: Timeout) -> Result<(), TransportError> {
    pipe.submit_out(data);
    let finished = complete(pipe, timeout)?;
    let written = finished.actual;
    finished.status.map_err(|fault| failure(fault, written))?;
    let expected = data.len();
    match written < expected {
        true => Err(TransportError::ShortWrite { expected, written }),
        false => Ok(()),
    }
}

/// A read that has been posted.
#[derive(Debug)]
#[must_use]
pub struct Posted {
    waiting: bool,
}

/// The reads of an IN endpoint, with what a buffer did not hold.
#[derive(Debug, Default)]
pub struct InQueue {
    kept: VecDeque<u8>,
}

impl InQueue {
    /// Starts a transfer for a buffer of `capacity` bytes, unless what is kept
    /// answers it.
    pub fn post(&mut self, pipe: &mut dyn Pipe, capacity: usize) -> Posted {
        let waiting = self.kept.is_empty();
        if waiting {
            let packet = pipe.max_packet_size().max(1);
            pipe.submit_in(capacity.max(1).next_multiple_of(packet));
        }
        Posted { waiting }
    }

    /// Fills `buffer` from the posted read and returns the length.
    pub fn finish(
        &mut self,
        pipe: &mut dyn Pipe,
        posted: Posted,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        if posted.waiting {
            let finished = complete(pipe, timeout)?;
            let actual = finished.actual;
            finished.status.map_err(|fault| failure(fault, actual))?;
            self.kept.extend(finished.data);
        }
        let length = buffer.len().min(self.kept.len());
        for (slot, byte) in buffer.iter_mut().zip(self.kept.drain(..length)) {
            *slot = byte;
        }
        Ok(length)
    }

    /// Gives a posted read up: its bytes are lost.
    pub fn abandon(&mut self, pipe: &mut dyn Pipe, posted: Posted) {
        if posted.waiting {
            pipe.cancel();
            drop(pipe.wait(CANCELLING));
        }
    }

    /// One read of the endpoint.
    pub fn read(
        &mut self,
        pipe: &mut dyn Pipe,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        let posted = self.post(pipe, buffer.len());
        self.finish(pipe, posted, buffer, timeout)
    }

    /// Forgets what was kept, as when the halt of the endpoint is cleared.
    pub fn clear(&mut self) {
        self.kept.clear();
    }
}

/// Whether configuration 1 is to be selected before claiming `interface`: only
/// for interface 0 when another one, or none, is active. Never for the DS339
/// (interface 3), whose chip can drop off the bus (`UsbConfiguration.cs` of the
/// Linux port).
#[must_use]
pub fn needs_configuration(active: Option<u8>, interface: u8) -> bool {
    interface == 0 && active != Some(1)
}
