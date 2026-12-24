//! Clearing a halt, which `nusb` does with a call of the system that takes no
//! deadline (`WinUsb_ResetPipe`): the endpoint is lent to a thread.

use std::collections::HashMap;

use crate::deadline::lend;
use crate::{Timeout, TransportError};

/// Runs `job` on the open endpoint `address`. Past the deadline the endpoint is
/// gone with the call, and the transport is `lost`.
pub(super) fn clear<E: Send + 'static>(
    open: &mut HashMap<u8, E>,
    address: u8,
    lost: &mut bool,
    timeout: Timeout,
    job: impl FnOnce(&mut E) -> Result<(), TransportError> + Send + 'static,
) -> Result<(), TransportError> {
    let endpoint = open.remove(&address).ok_or(TransportError::Disconnected)?;
    let (endpoint, outcome) = lend(endpoint, timeout, job);
    *lost = endpoint.is_none();
    open.extend(endpoint.map(|endpoint| (address, endpoint)));
    outcome
}
