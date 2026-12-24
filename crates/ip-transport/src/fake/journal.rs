//! What the fake device remembers of each operation.

use std::time::Duration;

use crate::{
    ControlRequest, Endpoint, InEndpoint, OutEndpoint, ReportId, SerialSettings, Timeout,
    TransportKind,
};

/// One operation a driver asked for, whether or not it succeeded.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(
    missing_docs,
    reason = "the fields are the arguments of the trait methods"
)]
pub enum Operation {
    /// A [`crate::FakeOpener`] opened a channel of this kind.
    Opened(TransportKind),
    /// The transport of an opened channel was dropped.
    Closed(TransportKind),
    /// The read half of [`crate::BulkTransport::write_with_pending_read`],
    /// posted before the write that follows in the journal.
    PendingRead {
        endpoint: InEndpoint,
        capacity: usize,
    },
    /// [`crate::BulkTransport::write`].
    BulkWrite {
        endpoint: OutEndpoint,
        data: Vec<u8>,
    },
    /// [`crate::BulkTransport::write_zlp`].
    ZeroLengthPacket { endpoint: OutEndpoint },
    /// [`crate::BulkTransport::read`].
    BulkRead {
        endpoint: InEndpoint,
        capacity: usize,
    },
    /// [`crate::BulkTransport::control_out`].
    ControlOut {
        request: ControlRequest,
        data: Vec<u8>,
    },
    /// [`crate::BulkTransport::control_in`].
    ControlIn {
        request: ControlRequest,
        capacity: usize,
    },
    /// [`crate::BulkTransport::clear_halt`].
    ClearHalt { endpoint: Endpoint },
    /// [`crate::HidTransport::write_report`].
    HidWrite { id: ReportId, data: Vec<u8> },
    /// [`crate::HidTransport::read_report`].
    HidRead { capacity: usize },
    /// [`crate::HidTransport::set_feature`].
    SetFeature { id: ReportId, data: Vec<u8> },
    /// [`crate::HidTransport::get_feature`].
    GetFeature { id: ReportId, capacity: usize },
    /// [`crate::SerialTransport::configure`].
    SerialConfigure(SerialSettings),
    /// [`crate::SerialTransport::send`].
    SerialWrite(Vec<u8>),
    /// [`crate::SerialTransport::receive`].
    SerialRead { capacity: usize },
    /// [`crate::SerialTransport::discard_input`].
    DiscardInput,
    /// [`crate::SerialTransport::discard_output`].
    DiscardOutput,
    /// [`crate::ScsiTransport::describe`].
    ScsiDescribe,
    /// [`crate::ScsiTransport::execute`] reading from the device.
    ScsiIn { cdb: Vec<u8>, capacity: usize },
    /// [`crate::ScsiTransport::execute`] writing, with no data if it has none.
    ScsiOut { cdb: Vec<u8>, data: Vec<u8> },
}

impl Operation {
    /// The bytes this operation carries to the device, if it is a write.
    #[must_use]
    pub fn payload(&self) -> Option<&[u8]> {
        match self {
            Self::BulkWrite { data, .. }
            | Self::ControlOut { data, .. }
            | Self::HidWrite { data, .. }
            | Self::SetFeature { data, .. }
            | Self::ScsiOut { data, .. }
            | Self::SerialWrite(data) => Some(data),
            Self::ZeroLengthPacket { .. } => Some(&[]),
            _ => None,
        }
    }
}

/// One entry of the journal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// Instant on the fake clock when the operation started; zero without one.
    pub at: Duration,
    /// Deadline the driver gave; none for a closing.
    pub timeout: Option<Timeout>,
    /// What the driver asked for.
    pub operation: Operation,
}
