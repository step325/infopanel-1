//! A message of one or more writes, which the panel reads whole: cut short, the
//! panel takes what follows for the rest of it, and the protocols have no way to
//! resynchronize. So nothing more is written on that connection.
//!
//! The exit budget of a stop only says whether a message may start: its first
//! write has the whole deadline, and the others that of a message under way.

use ip_transport::TransportError;

use super::talk::Talk;
use crate::PanelError;
use crate::message::{Owed, owed, under_way};

impl Talk<'_> {
    /// Sends `writes` as one message. A stop seen once it has begun does not cut
    /// it: each write keeps its own deadline, so that a panel that takes nothing
    /// is given up, and all of them have [`crate::message::STOP_CEILING`]. A message partly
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
                (_, Some(stopped)) => match under_way(self.port.timeout, stopped, self.clock.now())
                {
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
        match owed(&error, sent, left) {
            Owed::Cut(waited) => self.cut(waited),
            // With grouped blocks the first one is already a lot: `left` is
            // the most.
            Owed::Unknown => {
                self.port.unfinished = Some(left);
                error.into()
            }
            Owed::Nothing => error.into(),
        }
    }

    /// Ends the session, the panel waiting for `left` more bytes.
    fn cut(&mut self, left: usize) -> PanelError {
        self.port.unfinished = Some(left);
        PanelError::Unfinished(left)
    }
}
