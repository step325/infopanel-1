//! Reading what a panel answers, each read and the whole with a deadline.

use std::time::Duration;

use ip_transport::{Timeout, TransportError};

use super::port::{IO, Port};
use crate::{PanelError, RunContext};

/// Our limit on a whole answer: the C# looks for the magic for as long as bytes
/// keep coming.
const WHOLE: Duration = Duration::from_millis(4000);

pub(super) struct Reader<'a, 'b> {
    port: &'a mut Port,
    context: RunContext<'b>,
    end: Duration,
}

impl<'a, 'b> Reader<'a, 'b> {
    pub fn new(port: &'a mut Port, context: RunContext<'b>, within: Duration) -> Self {
        let end = context.clock.now().saturating_add(within);
        Self { port, context, end }
    }

    /// One read into `buffer`; zero for a silence or once the time is over.
    pub fn some(&mut self, buffer: &mut [u8]) -> Result<usize, PanelError> {
        if self.context.stop.is_stopped() {
            return Err(PanelError::Stopped);
        }
        let left = self.end.saturating_sub(self.context.clock.now());
        if left.is_zero() {
            return Ok(0);
        }
        let left = u32::try_from(left.as_millis()).unwrap_or(u32::MAX);
        let timeout = IO.min(Timeout::from_millis(left));
        match self.port.transport.receive(buffer, timeout) {
            Ok(read) => Ok(read),
            Err(TransportError::Timeout { .. }) => Ok(0),
            Err(error) => Err(error.into()),
        }
    }

    /// Fills `buffer`; false if the bytes stop coming.
    fn all(&mut self, buffer: &mut [u8]) -> Result<bool, PanelError> {
        let mut filled = 0;
        while filled < buffer.len() {
            match self.some(&mut buffer[filled..])? {
                0 => return Ok(false),
                read => filled += read,
            }
        }
        Ok(true)
    }

    fn byte(&mut self) -> Result<Option<u8>, PanelError> {
        let mut one = [0];
        Ok(self.all(&mut one)?.then_some(one[0]))
    }
}

/// The payload of one reply frame (`JLD:140-185`): none for silence or for what
/// is not a frame. The command and the sum are not looked at.
pub(super) fn frame(
    port: &mut Port,
    context: RunContext<'_>,
) -> Result<Option<Vec<u8>>, PanelError> {
    let mut reader = Reader::new(port, context, WHOLE);
    loop {
        match reader.byte()? {
            Some(0x55) => break,
            Some(_) => {}
            None => return Ok(None),
        }
    }
    if reader.byte()? != Some(0xaa) {
        return Ok(None);
    }
    let mut head = [0; 3];
    if !reader.all(&mut head)? {
        return Ok(None);
    }
    let length = usize::from(u16::from_le_bytes([head[0], head[1]]));
    if length < 7 {
        return Ok(None);
    }
    let mut rest = vec![0; length - 7 + 2];
    if !reader.all(&mut rest)? {
        return Ok(None);
    }
    rest.truncate(length - 7);
    Ok(Some(rest))
}
