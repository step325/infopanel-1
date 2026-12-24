//! A message of one or more writes, which the panel reads whole: cut short, the
//! panel takes what follows for the rest of it, and the protocols have no way to
//! resynchronize.

use std::sync::atomic::Ordering;
use std::time::Duration;

use ip_transport::{Timeout, TransportError};

use super::talk::Talk;
use crate::PanelError;

/// The slowest a message under way is waited for: the line at 115200 baud.
const LINE_RATE: u128 = 11_520;
/// Zeros of one write of the filler, in whole blocks of revisions C and E.
const FILLER: usize = 4000;

/// How far a message has gone.
struct Progress {
    sent: usize,
    left: usize,
    since: Duration,
    /// When it is given up, once a stop has been seen.
    end: Option<Duration>,
}

impl Talk<'_> {
    /// Sends `writes` as one message. A stop seen once it has begun does not cut
    /// it: its rest has then the exit budget plus twice the time it needs at the
    /// speed seen so far, never below that of the line. What the panel does not
    /// get is noted in the port.
    pub fn message(&mut self, writes: &[&[u8]]) -> Result<(), PanelError> {
        let mut progress = Progress {
            sent: 0,
            left: writes.iter().map(|write| write.len()).sum(),
            since: self.clock.now(),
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
            let spent = now.saturating_sub(progress.since).as_micros().max(1);
            let rate = (progress.sent as u128 * 1_000_000 / spent).max(LINE_RATE);
            let needed = (progress.left as u128 * 2_000 / rate) as u64;
            now.saturating_add(budget + Duration::from_millis(needed))
        });
        let remaining = end.saturating_sub(now).as_millis();
        if remaining == 0 {
            return Err(TransportError::Timeout { transferred: 0 });
        }
        let remaining = u32::try_from(remaining).unwrap_or(u32::MAX);
        Ok(self.port.timeout.min(Timeout::from_millis(remaining)))
    }

    /// Notes what the panel still waits for. One that is gone starts over, and
    /// one that got nothing of the message waits for nothing.
    fn cut(&self, progress: &Progress, error: &TransportError) {
        let part = match error {
            TransportError::Disconnected => return,
            TransportError::Timeout { transferred } => *transferred,
            _ => 0,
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
        let gone = PanelError::Transport(TransportError::Disconnected);
        // Cut again, the rest is noted; with nothing gone, all of it is due.
        if sent.as_ref().is_err_and(|error| *error != gone) {
            let relaxed = Ordering::Relaxed;
            let _ = self.port.owed.compare_exchange(0, owed, relaxed, relaxed);
        }
        sent
    }
}
