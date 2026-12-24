//! The handle a test uses to prepare and inspect a fake device.

use std::sync::{Arc, Mutex, MutexGuard};

use super::state::{Reply, State};
use super::{FakeClock, Operation, Record, lock};
use crate::{
    EndpointInfo, ReportId, ReportLengths, ScsiDescriptor, Timeout, TransportError, TransportKind,
};

/// Records the closing of a channel when its last handle is dropped.
#[derive(Debug)]
struct Channel {
    state: Arc<Mutex<State>>,
    kind: TransportKind,
    /// [`State::generation`] at the opening.
    generation: u64,
}

impl Drop for Channel {
    fn drop(&mut self) {
        let mut state = lock(&self.state);
        if self.generation == state.generation {
            state.forget_input(self.kind);
        }
        state.note(Operation::Closed(self.kind), None);
    }
}

/// A device that records what it is told and answers with prepared replies.
///
/// It implements the four transports, so a panel with two channels (HID and
/// bulk) keeps one journal and a test sees their order. Clones share the state:
/// a test keeps one and gives the other to the driver.
#[derive(Debug, Clone, Default)]
pub struct FakeDevice {
    state: Arc<Mutex<State>>,
    /// Set on the handles a [`super::FakeOpener`] gives to the drivers.
    channel: Option<Arc<Channel>>,
}

impl FakeDevice {
    /// A connected device with no prepared reply.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A device whose timeouts take their time on `clock`, which also dates
    /// the journal.
    #[must_use]
    pub fn with_clock(clock: FakeClock) -> Self {
        let device = Self::new();
        device.state().clock = Some(clock);
        device
    }

    /// The state as seen by this handle.
    pub(super) fn state(&self) -> MutexGuard<'_, State> {
        let mut state = lock(&self.state);
        let opened = self.channel.as_ref().map(|channel| channel.generation);
        state.stale = opened.is_some_and(|generation| generation != state.generation);
        state
    }

    /// The handle of an opened channel, apart from that of the test.
    pub(super) fn open_channel(
        &self,
        kind: TransportKind,
        timeout: Timeout,
    ) -> Result<Self, TransportError> {
        let mut state = self.state();
        state.check_connected()?;
        state.note(Operation::Opened(kind), Some(timeout));
        let channel = Channel {
            state: Arc::clone(&self.state),
            kind,
            generation: state.generation,
        };
        Ok(Self {
            state: Arc::clone(&self.state),
            channel: Some(Arc::new(channel)),
        })
    }

    /// Queues the answer to the next read, of any transport.
    pub fn push_read(&self, data: &[u8]) {
        self.push_report(ReportId::Unnumbered, data);
    }

    /// Queues an answer with a HID report number.
    pub fn push_report(&self, id: ReportId, data: &[u8]) {
        let data = data.to_vec();
        let reply = Reply {
            id,
            data,
            arrived: false,
        };
        self.state().replies.push_back(Ok(reply));
    }

    /// Makes the next unanswered read fail.
    pub fn push_read_error(&self, error: TransportError) {
        self.state().replies.push_back(Err(error));
    }

    /// Lets `skip` writes succeed and fails the one after with `error`. Calls
    /// queue up. Writes are what [`Operation::payload`] covers.
    pub fn fail_write(&self, skip: usize, error: TransportError) {
        let mut state = self.state();
        state.write_faults.extend(std::iter::repeat_n(None, skip));
        state.write_faults.push_back(Some(error));
    }

    /// Like [`FakeDevice::fail_write`] for the operations that move no data:
    /// `clear_halt`, `configure`, `discard_input`, `discard_output` and
    /// `describe`.
    pub fn fail_control(&self, skip: usize, error: TransportError) {
        let mut state = self.state();
        state.control_faults.extend(std::iter::repeat_n(None, skip));
        state.control_faults.push_back(Some(error));
    }

    /// Sets the endpoints of the bulk interface.
    pub fn set_endpoints(&self, endpoints: Vec<EndpointInfo>) {
        self.state().endpoints = endpoints;
    }

    /// Unplugs the device: every operation fails until [`FakeDevice::reconnect`],
    /// and the channels opened so far fail for good.
    pub fn disconnect(&self) {
        self.state().unplug();
    }

    /// Plugs the device back in, with no endpoint halted and no input buffered.
    pub fn reconnect(&self) {
        self.state().replug();
    }

    /// Sets the HID report sizes; longer reports are then refused.
    pub fn set_report_lengths(&self, lengths: ReportLengths) {
        self.state().report_lengths = Some(lengths);
    }

    /// Sets the strings of the SCSI descriptor.
    pub fn set_scsi_descriptor(&self, vendor: &str, product: &str) {
        self.state().descriptor = ScsiDescriptor {
            vendor: vendor.to_owned(),
            product: product.to_owned(),
        };
    }

    /// The journal so far.
    #[must_use]
    pub fn records(&self) -> Vec<Record> {
        self.state().records.clone()
    }

    /// The operations of the journal, without instants and deadlines.
    #[must_use]
    pub fn operations(&self) -> Vec<Operation> {
        let state = self.state();
        state.records.iter().map(|r| r.operation.clone()).collect()
    }

    /// The bytes of every write, failed ones included, in order.
    #[must_use]
    pub fn sent(&self) -> Vec<Vec<u8>> {
        let state = self.state();
        let payloads = state.records.iter().filter_map(|r| r.operation.payload());
        payloads.map(<[u8]>::to_vec).collect()
    }

    /// Prepared replies not yet used.
    #[must_use]
    pub fn remaining_replies(&self) -> usize {
        self.state().replies.len()
    }
}
