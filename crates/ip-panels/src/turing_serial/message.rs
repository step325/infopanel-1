//! A message of one or more writes, which the panel reads whole: cut short, the
//! panel takes what follows for the rest of it, and the protocols have no way to
//! resynchronize. So nothing more is written on that connection.
//!
//! The exit budget of a stop only says whether a message may start: its first
//! write has the whole deadline, and the others that of a message under way.

use std::time::Duration;

use ip_transport::{Timeout, TransportError};

use super::talk::Talk;
use crate::PanelError;

/// The longest a message under way is carried on after a stop is seen. Our
/// choice, not observed in the C#, which waits for as long as it takes. A whole
/// picture of revision A is one message, 26.7 s at 115200 baud: a slow but sound
/// panel is never cut. One that takes nothing is given up by the deadline of a
/// write, so this is only against a line that trickles.
pub(super) const STOP_CEILING: Duration = Duration::from_secs(30);

/// The bytes that left of a write, if the failure tells. The others do not: a
/// port may report an unplugging, or a panel still there, by a system error.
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
    /// gone ends the session with [`PanelError::Unfinished`]; so does a failure
    /// that does not tell how much left, reported as the transport gave it.
    pub fn message(&mut self, writes: &[&[u8]]) -> Result<(), PanelError> {
        self.port.intact()?;
        let mut sent = 0;
        let mut left: usize = writes.iter().map(|write| write.len()).sum();
        for write in writes {
            let timeout = match (sent, self.stopping()) {
                (0, _) => {
                    self.deadline()?;
                    self.port.timeout
                }
                (_, None) => self.port.timeout,
                (_, Some(stopped)) => match self.under_way(stopped) {
                    Some(timeout) => timeout,
                    None => return Err(self.cut(left)),
                },
            };
            if let Err(error) = self.port.transport.send(write, timeout) {
                return Err(self.failed(error, sent, left));
            }
            sent += write.len();
            left -= write.len();
        }
        Ok(())
    }

    /// What a failed write makes of a message of which `sent` bytes had left
    /// and `left` had not.
    fn failed(&mut self, error: TransportError, sent: usize, left: usize) -> PanelError {
        match taken_before(&error) {
            Some(part) if sent + part > 0 && part < left => self.cut(left - part),
            // How much of this write left is not known, and with grouped blocks
            // the first one is already a lot: `left` is the most.
            None => {
                self.port.unfinished = Some(left);
                error.into()
            }
            _ => error.into(),
        }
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
