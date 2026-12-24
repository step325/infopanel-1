//! The fake as a USB interface.

use std::time::Duration;

use super::state::{State, fill, fill_truncated};
use super::{FakeDevice, Operation};
use crate::{
    BulkRead, BulkTransport, BulkWrite, ControlRequest, Endpoint, EndpointInfo, InEndpoint,
    OutEndpoint, Timeout, TransportError,
};

/// Refuses a read that could receive nothing.
fn check_buffer(buffer: &[u8]) -> Result<(), TransportError> {
    if buffer.is_empty() {
        return Err(TransportError::InvalidRequest("empty read buffer"));
    }
    Ok(())
}

impl FakeDevice {
    /// A write on a bulk endpoint, empty for a zero-length packet.
    fn bulk_out(
        &self,
        endpoint: OutEndpoint,
        operation: Operation,
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        let mut state = self.state();
        state.begin(operation, timeout)?;
        state.on_endpoint(endpoint.into(), |state| state.planned_write(timeout))
    }

    /// The answer to a read already in the journal.
    fn bulk_answer(
        &self,
        endpoint: InEndpoint,
        buffer: &mut [u8],
        wait: Duration,
    ) -> Result<usize, TransportError> {
        self.state().on_endpoint(endpoint.into(), |state| {
            state.bulk_transfer(endpoint, buffer, wait)
        })
    }
}

impl State {
    /// One IN transfer: what is left of the previous one of the endpoint comes
    /// before the prepared replies.
    fn bulk_transfer(
        &mut self,
        endpoint: InEndpoint,
        buffer: &mut [u8],
        wait: Duration,
    ) -> Result<usize, TransportError> {
        let mut data = match self.bulk_rest.remove(&endpoint) {
            Some(rest) => rest,
            None => self.answer(wait)?.data,
        };
        let length = fill_truncated(buffer, &data);
        data.drain(..length);
        if !data.is_empty() {
            self.bulk_rest.insert(endpoint, data);
        }
        Ok(length)
    }
}

impl BulkTransport for FakeDevice {
    fn endpoints(&self) -> Vec<EndpointInfo> {
        self.state().endpoints.clone()
    }

    fn write(
        &mut self,
        endpoint: OutEndpoint,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        if data.is_empty() {
            let reason = "empty bulk write, use write_zlp";
            return Err(TransportError::InvalidRequest(reason));
        }
        let data = data.to_vec();
        let operation = Operation::BulkWrite { endpoint, data };
        self.bulk_out(endpoint, operation, timeout)
    }

    fn write_zlp(&mut self, endpoint: OutEndpoint, timeout: Timeout) -> Result<(), TransportError> {
        let operation = Operation::ZeroLengthPacket { endpoint };
        self.bulk_out(endpoint, operation, timeout)
    }

    fn read(
        &mut self,
        endpoint: InEndpoint,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        check_buffer(buffer)?;
        let capacity = buffer.len();
        let operation = Operation::BulkRead { endpoint, capacity };
        self.state().begin(operation, timeout)?;
        self.bulk_answer(endpoint, buffer, timeout.as_duration())
    }

    fn control_in(
        &mut self,
        request: ControlRequest,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        let capacity = buffer.len();
        let operation = Operation::ControlIn { request, capacity };
        let reply = self.state().reply(operation, timeout)?;
        fill(buffer, &reply.data)
    }

    fn control_out(
        &mut self,
        request: ControlRequest,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        let data = data.to_vec();
        let operation = Operation::ControlOut { request, data };
        self.state().write(operation, timeout)
    }

    fn clear_halt(&mut self, endpoint: Endpoint, timeout: Timeout) -> Result<(), TransportError> {
        let mut state = self.state();
        state.control(Operation::ClearHalt { endpoint }, timeout)?;
        state.halted.remove(&endpoint);
        Ok(())
    }

    fn write_with_pending_read(
        &mut self,
        write: BulkWrite<'_>,
        read: BulkRead<'_>,
    ) -> Result<Result<usize, TransportError>, TransportError> {
        check_buffer(read.buffer)?;
        let posted = Operation::PendingRead {
            endpoint: read.endpoint,
            capacity: read.buffer.len(),
        };
        self.state().note(posted, Some(read.timeout));
        if let Some(clock) = &self.state().clock {
            clock.advance(read.lead);
        }
        self.write(write.endpoint, write.data, write.timeout)?;
        // The deadline runs from the posting: the lead has used part of it.
        let wait = read.timeout.as_duration().saturating_sub(read.lead);
        Ok(self.bulk_answer(read.endpoint, read.buffer, wait))
    }
}
