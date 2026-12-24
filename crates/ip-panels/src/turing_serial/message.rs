//! A message of one or more writes, which the panel reads whole: cut short, the
//! panel takes what follows for the rest of it, and the protocols have no way to
//! resynchronize. So nothing more is written on that connection.

use std::time::Duration;

use ip_transport::{Timeout, TransportError};

use super::talk::Talk;
use crate::PanelError;

/// The longest a message under way is carried on after a stop is seen. Our
/// choice, not observed in the C#, which waits for as long as it takes. A whole
/// picture of revision A is one message, 26.7 s at 115200 baud: a slow but sound
/// panel is never cut. One that takes nothing is given up by the deadline of a
/// write, so this is only against a line that trickles.
const STOP_CEILING: Duration = Duration::from_secs(30);

/// The bytes that left of a write that failed with the panel still there. None
/// if it may be gone: a port tells of an unplugging by a system error too.
fn taken_before(error: &TransportError) -> Option<usize> {
    match error {
        TransportError::Timeout { transferred } => Some(*transferred),
        TransportError::ShortWrite { written, .. } => Some(*written),
        _ => None,
    }
}

impl Talk<'_> {
    /// Sends `writes` as one message. A stop seen once it has begun does not cut
    /// it: each write keeps its own deadline, so that a panel that takes nothing
    /// is given up, and all of them have [`STOP_CEILING`]. A message partly
    /// gone ends the session with [`PanelError::Unfinished`].
    pub fn message(&mut self, writes: &[&[u8]]) -> Result<(), PanelError> {
        self.port.intact()?;
        let mut sent = 0;
        let mut left: usize = writes.iter().map(|write| write.len()).sum();
        for write in writes {
            let timeout = match self.stopping() {
                Some(stopped) if sent > 0 => match self.under_way(stopped) {
                    Some(timeout) => timeout,
                    None => return Err(self.cut(left)),
                },
                _ => self.deadline()?,
            };
            if let Err(error) = self.port.transport.send(write, timeout) {
                return Err(match taken_before(&error) {
                    Some(part) if sent + part > 0 && part < left => self.cut(left - part),
                    _ => error.into(),
                });
            }
            sent += write.len();
            left -= write.len();
        }
        Ok(())
    }

    /// The deadline of a further write of a message under way at a stop; none
    /// once the ceiling is passed.
    fn under_way(&self, stopped: Duration) -> Option<Timeout> {
        let end = stopped.saturating_add(STOP_CEILING);
        let remaining = end.saturating_sub(self.clock.now()).as_millis();
        let remaining = u32::try_from(remaining).unwrap_or(u32::MAX);
        (remaining > 0).then(|| self.port.timeout.min(Timeout::from_millis(remaining)))
    }

    /// Ends the session, the panel waiting for `left` more bytes.
    fn cut(&mut self, left: usize) -> PanelError {
        self.port.unfinished = Some(left);
        PanelError::Unfinished(left)
    }
}
