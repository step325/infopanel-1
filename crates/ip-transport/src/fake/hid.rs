//! The fake as a HID interface.

use super::state::fill_truncated;
use super::{FakeDevice, Operation};
use crate::{HidTransport, InputReport, ReportId, ReportLengths, Timeout, TransportError};

/// Refuses a report the descriptor has no room for.
fn check_length(length: usize, limit: Option<usize>) -> Result<(), TransportError> {
    match limit {
        Some(limit) if length > limit => Err(TransportError::InvalidRequest(
            "report longer than the descriptor allows",
        )),
        _ => Ok(()),
    }
}

impl HidTransport for FakeDevice {
    fn report_lengths(&self) -> ReportLengths {
        self.state().report_lengths.unwrap_or_default()
    }

    fn write_report(
        &mut self,
        id: ReportId,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        let mut state = self.state();
        check_length(data.len(), state.report_lengths.map(|l| l.output))?;
        let data = data.to_vec();
        state.write(Operation::HidWrite { id, data }, timeout)
    }

    fn read_report(
        &mut self,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<InputReport, TransportError> {
        let capacity = buffer.len();
        let operation = Operation::HidRead { capacity };
        let reply = self.state().reply(operation, timeout)?;
        let len = fill_truncated(buffer, &reply.data);
        Ok(InputReport { id: reply.id, len })
    }

    fn set_feature(
        &mut self,
        id: ReportId,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<(), TransportError> {
        let mut state = self.state();
        check_length(data.len(), state.report_lengths.map(|l| l.feature))?;
        let data = data.to_vec();
        state.write(Operation::SetFeature { id, data }, timeout)
    }

    fn get_feature(
        &mut self,
        id: ReportId,
        buffer: &mut [u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        let capacity = buffer.len();
        let operation = Operation::GetFeature { id, capacity };
        let reply = self.state().reply(operation, timeout)?;
        Ok(fill_truncated(buffer, &reply.data))
    }
}
