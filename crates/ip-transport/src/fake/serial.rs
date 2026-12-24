//! The fake as a serial port: prepared replies form a stream of bytes.

use super::state::fill_truncated;
use super::{FakeDevice, Operation};
use crate::{SerialSettings, SerialTransport, Timeout, TransportError};

impl SerialTransport for FakeDevice {
    fn configure(
        &mut self,
        settings: &SerialSettings,
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        let operation = Operation::SerialConfigure(*settings);
        self.state().begin(operation, timeout)
    }

    fn send(&mut self, data: &[u8], timeout: Timeout) -> Result<(), TransportError> {
        if data.is_empty() {
            return Err(TransportError::InvalidRequest("empty serial write"));
        }
        let operation = Operation::SerialWrite(data.to_vec());
        self.state().write(operation, timeout)
    }

    /// An empty prepared reply is a silence: the read times out.
    fn receive(&mut self, buffer: &mut [u8], timeout: Timeout) -> Result<usize, TransportError> {
        if buffer.is_empty() {
            return Err(TransportError::InvalidRequest("empty read buffer"));
        }
        let capacity = buffer.len();
        let mut state = self.state();
        let mut reply = state.reply(Operation::SerialRead { capacity }, timeout)?;
        if reply.data.is_empty() {
            return state.silence(timeout);
        }
        let length = fill_truncated(buffer, &reply.data);
        reply.data.drain(..length);
        if !reply.data.is_empty() {
            state.replies.push_front(Ok(reply));
        }
        Ok(length)
    }

    /// Not recorded: drivers poll it.
    fn bytes_available(&mut self, _timeout: Timeout) -> Result<usize, TransportError> {
        let state = self.state();
        state.check_connected()?;
        let next = state.replies.front().and_then(|r| r.as_ref().ok());
        Ok(next.map_or(0, |reply| reply.data.len()))
    }

    /// The prepared replies stay: they stand for what the device sends later.
    fn discard_input(&mut self, timeout: Timeout) -> Result<(), TransportError> {
        self.state().begin(Operation::DiscardInput, timeout)
    }

    fn discard_output(&mut self, timeout: Timeout) -> Result<(), TransportError> {
        self.state().begin(Operation::DiscardOutput, timeout)
    }
}
