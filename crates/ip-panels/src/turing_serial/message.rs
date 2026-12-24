//! A message of one or more writes, which the panel reads whole: cut short, the
//! panel takes what follows for the rest of it, and the protocols have no way to
//! resynchronize.

use std::sync::atomic::Ordering;
use std::time::Duration;

use ip_transport::{Timeout, TransportError};

use super::talk::Talk;
use crate::PanelError;

/// The slowest a message under way is waited for: the line at 115200 baud.
const LINE_RATE: u64 = 11_520;
/// Zeros of one write of the filler, in whole blocks of revisions C and E.
const FILLER: usize = 4000;

/// How far a message has gone.
struct Progress {
    sent: usize,
    left: usize,
    /// When it is given up, once a stop has been seen.
    end: Option<Duration>,
}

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
    /// is given up, and all of them have the exit budget plus twice the time of
    /// what is left at the speed of the line. The speed seen so far is not
    /// trusted: the first writes may only have filled the buffers of the system.
    /// What the panel does not get is noted in the port.
    pub fn message(&mut self, writes: &[&[u8]]) -> Result<(), PanelError> {
        let mut progress = Progress {
            sent: 0,
            left: writes.iter().map(|write| write.len()).sum(),
            end: None,
        };
        for write in writes {
            let timeout = match (progress.sent, self.stopping()) {
                (0, _) | (_, None) => self.deadline()?,
                (_, Some(budget)) => self
                    .under_way(&mut progress, budget)
                    .inspect_err(|error| self.cut(&progress, error))?,
            };
            if let Err(error) = self.port.transport.send(write, timeout) {
                self.cut(&progress, &error);
                return Err(error.into());
            }
            progress.sent += write.len();
            progress.left -= write.len();
        }
        Ok(())
    }

    /// The deadline of a further write of a message under way at a stop.
    fn under_way(
        &self,
        progress: &mut Progress,
        budget: Duration,
    ) -> Result<Timeout, TransportError> {
        let now = self.clock.now();
        let end = *progress.end.get_or_insert_with(|| {
            let needed = progress.left as u64 * 2_000 / LINE_RATE;
            now.saturating_add(budget + Duration::from_millis(needed))
        });
        let remaining = end.saturating_sub(now).as_millis();
        if remaining == 0 {
            return Err(TransportError::Timeout { transferred: 0 });
        }
        let remaining = u32::try_from(remaining).unwrap_or(u32::MAX);
        Ok(self.port.timeout.min(Timeout::from_millis(remaining)))
    }

    /// Notes what the panel still waits for. One that got nothing of the message
    /// waits for nothing, and so does one that may be gone: plugged in again it
    /// starts over, and would take the filler for commands.
    fn cut(&self, progress: &Progress, error: &TransportError) {
        let Some(part) = taken_before(error) else {
            return;
        };
        let left = progress.left.saturating_sub(part);
        if progress.sent + part > 0 && left > 0 {
            self.port.owed.store(left, Ordering::Relaxed);
        }
    }

    /// Makes up with zeros what a message cut in an earlier session left the
    /// panel waiting for, so that what follows is read as commands. Deduced: not
    /// tried on a panel.
    pub fn realign(&mut self) -> Result<(), PanelError> {
        let owed = self.port.owed.swap(0, Ordering::Relaxed);
        if owed == 0 {
            return Ok(());
        }
        let zeros = vec![0; owed];
        let writes: Vec<&[u8]> = zeros.chunks(FILLER).collect();
        let sent = self.message(&writes);
        let gone =
            matches!(&sent, Err(PanelError::Transport(error)) if taken_before(error).is_none());
        // Cut again, the rest is noted; with nothing gone, all of it is due.
        if sent.is_err() && !gone {
            let relaxed = Ordering::Relaxed;
            let _ = self.port.owed.compare_exchange(0, owed, relaxed, relaxed);
        }
        sent
    }
}
