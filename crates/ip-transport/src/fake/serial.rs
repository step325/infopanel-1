//! The fake as a serial port. Each prepared reply is one arrival of bytes: a
//! read takes from one only, and the next has not arrived until it is used up.
//! Once a read has taken part of an arrival, the rest is in the buffer of the
//! port: discarding the input, closing and unplugging lose it.

use super::{FakeDevice, Operation};
use crate::{SerialSettings, SerialTransport, Timeout, TransportError};

impl SerialTransport for FakeDevice {
    fn configure(
        &mut self,
        settings: &SerialSettings,
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        let operation = Operation::SerialConfigure(*settings);
        self.state().control(operation, timeout)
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
        let reply = state.reply(Operation::SerialRead { capacity }, timeout)?;
        if reply.data.is_empty() {
            return state.silence(timeout.as_duration());
        }
        Ok(state.hand_out(buffer, reply))
    }

    /// What is left of the current arrival. Not recorded: drivers poll it.
    fn bytes_available(&mut self, _timeout: Timeout) -> Result<usize, TransportError> {
        let state = self.state();
        state.check_connected()?;
        let next = state.replies.front().and_then(|r| r.as_ref().ok());
        Ok(next.map_or(0, |reply| reply.data.len()))
    }

    /// Drops the end of an arrival read in part. The replies no read has
    /// started stay: they stand for what the device sends later.
    fn discard_input(&mut self, timeout: Timeout) -> Result<(), TransportError> {
        let mut state = self.state();
        state.control(Operation::DiscardInput, timeout)?;
        state.drop_arrived();
        Ok(())
    }

    fn discard_output(&mut self, timeout: Timeout) -> Result<(), TransportError> {
        self.state().control(Operation::DiscardOutput, timeout)
    }
}
