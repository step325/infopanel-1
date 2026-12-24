//! USB bulk and control transfers.

use std::time::Duration;

use crate::{
    ControlRequest, Endpoint, EndpointInfo, InEndpoint, OutEndpoint, Timeout, TransportError,
};

// `UsbEndpointReader.ReadFlush` of LibUsbDotNet 2.2.75, the flush of the C#
// exchanges; observed by `tools/oracle/usbflush`.
const DRAIN_BUFFER: usize = 64;
const DRAIN_TIMEOUT: Timeout = Timeout::from_millis(10);
const DRAIN_READS: usize = 129;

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
    /// Deadline of the read, counted from the moment it is posted: it runs
    /// during [`BulkRead::lead`] too.
    pub timeout: Timeout,
    /// How long the read is left waiting before the write is sent; zero to
    /// send it at once (Ali waits 50 ms).
    pub lead: Duration,
}

/// A claimed USB interface with bulk endpoints.
pub trait BulkTransport: Send {
    /// Every endpoint of the active configuration, of all its interfaces, in
    /// descriptor order: the drivers pick theirs among them.
    fn endpoints(&self) -> Vec<EndpointInfo>;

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
    /// shorter than the buffer. A longer transfer is not an error: the buffer
    /// is filled and the rest comes first in the next reads of the endpoint,
    /// as WinUSB does by default (deduced from its documentation). So an
    /// implementation reads into its own buffer, a multiple of the packet
    /// size, and hands out what fits. What it has not handed out belongs to
    /// that endpoint and is lost when the transport is dropped.
    ///
    /// [`TransportError::Stalled`], here and on writes, halts the endpoint
    /// until [`BulkTransport::clear_halt`].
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

    /// Posts the read, waits [`BulkRead::lead`], then writes, so that the
    /// answer of the device finds the read waiting. The outer error is that of
    /// the write, the inner result that of the read.
    ///
    /// A write that fails, a partial one included ([`TransportError::ShortWrite`]),
    /// cancels the read: its bytes and its outcome are lost.
    ///
    /// There is no default: reading after writing is not the same thing.
    fn write_with_pending_read(
        &mut self,
        write: BulkWrite<'_>,
        read: BulkRead<'_>,
    ) -> Result<Result<usize, TransportError>, TransportError>;

    /// Throws away what the device has already sent, as `ReadFlush` of
    /// LibUsbDotNet: reads of 64 bytes with 10 ms until one fails, 129 at most;
    /// an empty read does not stop it. Returns the bytes discarded, those of a
    /// read that expired half way included. The only error is
    /// [`TransportError::Disconnected`].
    fn drain(&mut self, endpoint: InEndpoint) -> Result<usize, TransportError> {
        let mut buffer = [0; DRAIN_BUFFER];
        let mut discarded = 0;
        for _ in 0..DRAIN_READS {
            match self.read(endpoint, &mut buffer, DRAIN_TIMEOUT) {
                Ok(length) => discarded += length,
                Err(TransportError::Disconnected) => return Err(TransportError::Disconnected),
                Err(TransportError::Timeout { transferred }) => {
                    discarded += transferred;
                    break;
                }
                Err(_) => break,
            }
        }
        Ok(discarded)
    }
}
