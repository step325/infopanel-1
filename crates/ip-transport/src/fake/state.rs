//! What a fake device holds and how one operation goes.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use super::{FakeClock, Operation, Record};
use crate::{
    Clock, Endpoint, EndpointInfo, InEndpoint, ReportId, ReportLengths, ScsiDescriptor, Timeout,
    TransportError,
};

/// A prepared answer.
#[derive(Debug)]
pub(super) struct Reply {
    pub id: ReportId,
    pub data: Vec<u8>,
    /// Partly read, so the rest is already in the buffer of the system.
    pub arrived: bool,
}

#[derive(Debug, Default)]
pub(super) struct State {
    pub records: Vec<Record>,
    pub replies: VecDeque<Result<Reply, TransportError>>,
    pub write_faults: VecDeque<Option<TransportError>>,
    pub control_faults: VecDeque<Option<TransportError>>,
    pub halted: HashSet<Endpoint>,
    /// What is left of a bulk transfer longer than the buffer of its read.
    pub bulk_rest: HashMap<InEndpoint, Vec<u8>>,
    pub endpoints: Vec<EndpointInfo>,
    pub gone: bool,
    /// Grows at every unplugging: a channel of an older one is dead.
    pub generation: u64,
    /// Whether the handle that holds the state is a dead channel.
    pub stale: bool,
    pub clock: Option<FakeClock>,
    pub report_lengths: Option<ReportLengths>,
    pub descriptor: ScsiDescriptor,
}

impl State {
    /// Refuses everything on an unplugged device and on a dead channel.
    pub fn check_connected(&self) -> Result<(), TransportError> {
        if self.gone || self.stale {
            return Err(TransportError::Disconnected);
        }
        Ok(())
    }

    /// Adds an entry to the journal, dated by the clock.
    pub fn note(&mut self, operation: Operation, timeout: Option<Timeout>) {
        let at = self.clock.as_ref().map(Clock::now).unwrap_or_default();
        self.records.push(Record {
            at,
            timeout,
            operation,
        });
    }

    /// Records the attempt and refuses it if the device is gone.
    pub fn begin(&mut self, operation: Operation, timeout: Timeout) -> Result<(), TransportError> {
        self.note(operation, Some(timeout));
        self.check_connected()
    }

    /// An operation that carries data to the device.
    pub fn write(&mut self, operation: Operation, timeout: Timeout) -> Result<(), TransportError> {
        self.begin(operation, timeout)?;
        self.planned_write(timeout)
    }

    /// The outcome the test planned for the write under way.
    pub fn planned_write(&mut self, timeout: Timeout) -> Result<(), TransportError> {
        match self.write_faults.pop_front().flatten() {
            Some(error) => self.raise(error, timeout.as_duration()),
            None => Ok(()),
        }
    }

    /// An operation that neither carries nor brings data.
    pub fn control(
        &mut self,
        operation: Operation,
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        self.begin(operation, timeout)?;
        match self.control_faults.pop_front().flatten() {
            Some(error) => self.raise(error, timeout.as_duration()),
            None => Ok(()),
        }
    }

    /// A transfer on a bulk endpoint: a stall halts it until it is cleared.
    pub fn on_endpoint<T>(
        &mut self,
        endpoint: Endpoint,
        transfer: impl FnOnce(&mut Self) -> Result<T, TransportError>,
    ) -> Result<T, TransportError> {
        if self.halted.contains(&endpoint) {
            return Err(TransportError::Stalled);
        }
        let result = transfer(self);
        if matches!(result, Err(TransportError::Stalled)) {
            self.halted.insert(endpoint);
        }
        result
    }

    /// An operation answered by the next prepared reply.
    pub fn reply(
        &mut self,
        operation: Operation,
        timeout: Timeout,
    ) -> Result<Reply, TransportError> {
        self.begin(operation, timeout)?;
        self.answer(timeout.as_duration())
    }

    /// The next prepared reply, or the silence that follows them: a timeout
    /// takes `wait`, what is left of the deadline.
    pub fn answer(&mut self, wait: Duration) -> Result<Reply, TransportError> {
        match self.replies.pop_front() {
            Some(Ok(reply)) => Ok(reply),
            Some(Err(error)) => self.raise(error, wait),
            None => self.silence(wait),
        }
    }

    /// Copies what fits of a serial arrival; the rest is what the next read gets.
    pub fn hand_out(&mut self, buffer: &mut [u8], mut reply: Reply) -> usize {
        let length = fill_truncated(buffer, &reply.data);
        reply.data.drain(..length);
        if !reply.data.is_empty() {
            reply.arrived = true;
            self.replies.push_front(Ok(reply));
        }
        length
    }

    /// What a read of silence gives.
    pub fn silence<T>(&mut self, wait: Duration) -> Result<T, TransportError> {
        self.raise(TransportError::Timeout { transferred: 0 }, wait)
    }

    /// Fails with `error` after applying what it does to the device and the clock.
    fn raise<T>(&mut self, error: TransportError, wait: Duration) -> Result<T, TransportError> {
        match (&error, &self.clock) {
            (TransportError::Timeout { .. }, Some(clock)) => clock.advance(wait),
            (TransportError::Disconnected, _) => self.unplug(),
            _ => {}
        }
        Err(error)
    }
}

/// Copies a whole reply, as a bulk or SCSI transfer does.
pub(super) fn fill(buffer: &mut [u8], data: &[u8]) -> Result<usize, TransportError> {
    let capacity = buffer.len();
    let target = buffer
        .get_mut(..data.len())
        .ok_or(TransportError::Overflow {
            capacity,
            actual: data.len(),
        })?;
    target.copy_from_slice(data);
    Ok(data.len())
}

/// Copies what fits, as `hidapi` does with a report.
pub(super) fn fill_truncated(buffer: &mut [u8], data: &[u8]) -> usize {
    let length = buffer.len().min(data.len());
    buffer[..length].copy_from_slice(&data[..length]);
    length
}
