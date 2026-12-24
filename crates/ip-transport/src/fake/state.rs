//! What a fake device holds and how one operation goes.

use std::collections::VecDeque;

use super::{FakeClock, Operation, Record};
use crate::{Clock, ReportId, ReportLengths, ScsiDescriptor, Timeout, TransportError};

/// A prepared answer.
#[derive(Debug)]
pub(super) struct Reply {
    pub id: ReportId,
    pub data: Vec<u8>,
}

#[derive(Debug, Default)]
pub(super) struct State {
    pub records: Vec<Record>,
    pub replies: VecDeque<Result<Reply, TransportError>>,
    pub write_faults: VecDeque<Option<TransportError>>,
    pub gone: bool,
    pub clock: Option<FakeClock>,
    pub report_lengths: Option<ReportLengths>,
    pub descriptor: ScsiDescriptor,
}

impl State {
    /// Refuses everything on an unplugged device.
    pub fn check_connected(&self) -> Result<(), TransportError> {
        if self.gone {
            return Err(TransportError::Disconnected);
        }
        Ok(())
    }

    /// Records the attempt and refuses it if the device is gone.
    pub fn begin(&mut self, operation: Operation, timeout: Timeout) -> Result<(), TransportError> {
        let at = self.clock.as_ref().map(Clock::now).unwrap_or_default();
        self.records.push(Record {
            at,
            timeout,
            operation,
        });
        self.check_connected()
    }

    /// An operation that carries data to the device.
    pub fn write(&mut self, operation: Operation, timeout: Timeout) -> Result<(), TransportError> {
        self.begin(operation, timeout)?;
        match self.write_faults.pop_front().flatten() {
            Some(error) => self.raise(error, timeout),
            None => Ok(()),
        }
    }

    /// An operation answered by the next prepared reply.
    pub fn reply(
        &mut self,
        operation: Operation,
        timeout: Timeout,
    ) -> Result<Reply, TransportError> {
        self.begin(operation, timeout)?;
        match self.replies.pop_front() {
            Some(Ok(reply)) => Ok(reply),
            Some(Err(error)) => self.raise(error, timeout),
            None => self.silence(timeout),
        }
    }

    /// What a read of silence gives.
    pub fn silence<T>(&mut self, timeout: Timeout) -> Result<T, TransportError> {
        self.raise(TransportError::Timeout { transferred: 0 }, timeout)
    }

    /// Fails with `error` after applying what it does to the device and the clock.
    fn raise<T>(&mut self, error: TransportError, timeout: Timeout) -> Result<T, TransportError> {
        match (&error, &self.clock) {
            (TransportError::Timeout { .. }, Some(clock)) => clock.advance(timeout.as_duration()),
            (TransportError::Disconnected, _) => self.gone = true,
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
