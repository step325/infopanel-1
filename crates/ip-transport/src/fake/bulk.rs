//! The fake as a USB interface.

use super::state::fill;
use super::{FakeDevice, Operation};
use crate::{
    BulkTransport, ControlRequest, Endpoint, InEndpoint, OutEndpoint, Timeout, TransportError,
};

impl BulkTransport for FakeDevice {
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
        self.state().write(operation, timeout)
    }

    fn write_zlp(&mut self, endpoint: OutEndpoint, timeout: Timeout) -> Result<(), TransportError> {
        let operation = Operation::ZeroLengthPacket { endpoint };
        self.state().write(operation, timeout)
    }

    fn read(
        &mut self,
        endpoint: InEndpoint,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        if buffer.is_empty() {
            return Err(TransportError::InvalidRequest("empty read buffer"));
        }
        let capacity = buffer.len();
        let operation = Operation::BulkRead { endpoint, capacity };
        let reply = self.state().reply(operation, timeout)?;
        fill(buffer, &reply.data)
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
        let operation = Operation::ClearHalt { endpoint };
        self.state().begin(operation, timeout)
    }
}
