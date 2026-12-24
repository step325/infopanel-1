//! The fake as a SCSI disk.

use super::state::fill;
use super::{FakeDevice, Operation};
use crate::{ScsiData, ScsiDescriptor, ScsiTransport, Timeout, TransportError};

/// Longest command block the fake takes; the panels use 20 bytes.
const MAX_CDB: usize = 32;

impl ScsiTransport for FakeDevice {
    fn describe(&mut self, timeout: Timeout) -> Result<ScsiDescriptor, TransportError> {
        let mut state = self.state();
        state.control(Operation::ScsiDescribe, timeout)?;
        Ok(state.descriptor.clone())
    }

    fn execute(
        &mut self,
        cdb: &[u8],
        data: ScsiData<'_>,
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        if cdb.is_empty() || cdb.len() > MAX_CDB {
            return Err(TransportError::InvalidRequest(
                "command block of 1 to 32 bytes",
            ));
        }
        let cdb = cdb.to_vec();
        match data {
            ScsiData::None => self.command_out(cdb, &[], timeout),
            ScsiData::Out(data) => self.command_out(cdb, data, timeout),
            ScsiData::In(buffer) => {
                let capacity = buffer.len();
                let operation = Operation::ScsiIn { cdb, capacity };
                let reply = self.state().reply(operation, timeout)?;
                fill(buffer, &reply.data)
            }
        }
    }
}

impl FakeDevice {
    /// A command that carries `data`, possibly none, to the disk.
    fn command_out(
        &self,
        cdb: Vec<u8>,
        data: &[u8],
        timeout: Timeout,
    ) -> Result<usize, TransportError> {
        let operation = Operation::ScsiOut {
            cdb,
            data: data.to_vec(),
        };
        self.state().write(operation, timeout)?;
        Ok(data.len())
    }
}
