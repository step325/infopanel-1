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

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::Duration;

    use super::*;

    const SHORT: Timeout = Timeout::from_millis(50);
    const LONG: Timeout = Timeout::from_millis(5000);
    const ENDPOINT: u8 = 0x01;

    /// What `clear` leaves behind: its answer, the endpoints and `lost`.
    fn cleared(
        timeout: Timeout,
        job: impl FnOnce(&mut ()) -> Result<(), TransportError> + Send + 'static,
    ) -> (Result<(), TransportError>, HashMap<u8, ()>, bool) {
        let mut open = HashMap::from([(ENDPOINT, ())]);
        let mut lost = false;
        let outcome = clear(&mut open, ENDPOINT, &mut lost, timeout, job);
        (outcome, open, lost)
    }

    #[test]
    fn a_halt_cleared_in_time_gives_the_endpoint_back() {
        let (outcome, open, lost) = cleared(LONG, |()| Ok(()));
        assert_eq!(outcome, Ok(()));
        assert!(open.contains_key(&ENDPOINT) && !lost);
    }

    #[test]
    fn a_failure_in_time_gives_the_endpoint_back_too() {
        let (outcome, open, lost) = cleared(LONG, |()| Err(TransportError::Stalled));
        assert_eq!(outcome, Err(TransportError::Stalled));
        assert!(open.contains_key(&ENDPOINT) && !lost);
    }

    #[test]
    fn past_the_deadline_the_endpoint_and_the_transport_are_lost() {
        let (outcome, open, lost) = cleared(SHORT, |()| {
            thread::sleep(Duration::from_millis(500));
            Ok(())
        });
        assert_eq!(outcome, Err(TransportError::Timeout { transferred: 0 }));
        assert!(open.is_empty() && lost);
    }
}
