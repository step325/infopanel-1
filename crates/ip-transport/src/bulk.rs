//! USB bulk and control transfers.

use crate::{ControlRequest, Endpoint, InEndpoint, OutEndpoint, Timeout, TransportError};

/// Size of the reads of [`BulkTransport::drain`], as in `TuringDevice.ReadFlush`.
const DRAIN_BUFFER: usize = 512;

/// The write half of [`BulkTransport::write_with_pending_read`].
#[derive(Debug, Clone, Copy)]
pub struct BulkWrite<'a> {
    /// Endpoint to write to.
    pub endpoint: OutEndpoint,
    /// Bytes to send.
    pub data: &'a [u8],
    /// Deadline of the write.
    pub timeout: Timeout,
}

/// The read half of [`BulkTransport::write_with_pending_read`].
#[derive(Debug)]
pub struct BulkRead<'a> {
    /// Endpoint to read from.
    pub endpoint: InEndpoint,
    /// Where the answer goes.
    pub buffer: &'a mut [u8],
    /// Deadline of the read.
    pub timeout: Timeout,
}

/// A claimed USB interface with bulk endpoints.
pub trait BulkTransport: Send {
    /// Sends all of `data`, which is not empty, or fails: a partial transfer is
    /// [`TransportError::ShortWrite`] or [`TransportError::Timeout`]. No
    /// zero-length packet is added.
    fn write(
        &mut self,
        endpoint: OutEndpoint,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError>;

    /// Sends a zero-length packet.
    fn write_zlp(&mut self, endpoint: OutEndpoint, timeout: Timeout) -> Result<(), TransportError>;

    /// Reads one transfer into `buffer` and returns its length, which may be
    /// shorter than the buffer.
    fn read(
        &mut self,
        endpoint: InEndpoint,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError>;

    /// Control transfer from the device; returns the bytes received.
    fn control_in(
        &mut self,
        request: ControlRequest,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError>;

    /// Control transfer to the device.
    fn control_out(
        &mut self,
        request: ControlRequest,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError>;

    /// Clears the halt of an endpoint (`writer.Reset()` in the C#).
    fn clear_halt(&mut self, endpoint: Endpoint, timeout: Timeout) -> Result<(), TransportError>;

    /// Writes while a read is already waiting, as some init sequences do. The
    /// outer error is that of the write, the inner result that of the read.
    /// This default reads after writing; a transport that can post the read
    /// first overrides it.
    fn write_with_pending_read(
        &mut self,
        write: BulkWrite<'_>,
        read: BulkRead<'_>,
    ) -> Result<Result<usize, TransportError>, TransportError> {
        self.write(write.endpoint, write.data, write.timeout)?;
        Ok(self.read(read.endpoint, read.buffer, read.timeout))
    }

    /// Throws away what the device has already sent (`ReadFlush`): reads until
    /// one read is empty or times out, `max_reads` times at most. Returns the
    /// bytes discarded.
    fn drain(
        &mut self,
        endpoint: InEndpoint,
        timeout: Timeout,
        max_reads: usize,
    ) -> Result<usize, TransportError> {
        let mut buffer = [0; DRAIN_BUFFER];
        let mut discarded = 0;
        for _ in 0..max_reads {
            match self.read(endpoint, &mut buffer, timeout) {
                Ok(0) | Err(TransportError::Timeout { .. }) => break,
                Ok(length) => discarded += length,
                Err(error) => return Err(error),
            }
        }
        Ok(discarded)
    }
}
