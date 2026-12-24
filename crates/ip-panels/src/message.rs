//! What every driver does with a message that a stop or a failure catches half
//! way: a panel takes what follows a cut message for the rest of it, and the
//! protocols have no way to resynchronize (decision in PIANO.md).

use std::time::Duration;

use ip_transport::{Timeout, TransportError};

#[cfg(any(
    feature = "jpeg-serial",
    feature = "ms9132",
    feature = "thermalright",
    feature = "thermaltake"
))]
use crate::{PanelError, RunContext};

/// The longest a message under way is carried on after a stop is seen. Our
/// choice, not observed in the C#, which waits for as long as it takes. A whole
/// picture of serial revision A is one message, 26.7 s at 115200 baud: a slow
/// but sound panel is never cut. One that takes nothing is given up by the
/// deadline of a write, so this is only against a line that trickles.
pub(crate) const STOP_CEILING: Duration = Duration::from_secs(30);

/// What a failed write leaves of a message.
pub(crate) enum Owed {
    /// The message is cut: the panel waits for this many bytes more.
    Cut(usize),
    /// The failure does not tell how much left: all of what was missing at
    /// most.
    Unknown,
    /// Nothing of the message left, or nothing of it is missing.
    Nothing,
}

/// Reads the failure of a write of a message of which `sent` bytes had left and
/// `left` had not, the failed write among them.
pub(crate) fn owed(error: &TransportError, sent: usize, left: usize) -> Owed {
    // Only these tell how much of the write left: a system error may be an
    // unplugging, or a panel still there.
    let part = match error {
        TransportError::Timeout { transferred } => *transferred,
        TransportError::ShortWrite { written, .. } => *written,
        _ => return Owed::Unknown,
    };
    if sent + part > 0 && part < left {
        Owed::Cut(left - part)
    } else {
        Owed::Nothing
    }
}

/// The deadline of a further write of a message under way at a stop seen at
/// `stopped`; none once [`STOP_CEILING`] has passed.
pub(crate) fn under_way(timeout: Timeout, stopped: Duration, now: Duration) -> Option<Timeout> {
    let end = stopped.saturating_add(STOP_CEILING);
    let remaining = end.saturating_sub(now).as_millis();
    let remaining = u32::try_from(remaining).unwrap_or(u32::MAX);
    (remaining > 0).then(|| timeout.min(Timeout::from_millis(remaining)))
}

/// What a failed write becomes for a message of which `sent` bytes had left and
/// `left` had not: [`PanelError::Unfinished`] if it is known to be cut.
#[cfg(any(
    feature = "jpeg-serial",
    feature = "ms9132",
    feature = "thermalright",
    feature = "thermaltake"
))]
pub(crate) fn failed_write(error: TransportError, sent: usize, left: usize) -> PanelError {
    match owed(&error, sent, left) {
        Owed::Cut(waited) => PanelError::Unfinished(waited),
        Owed::Unknown | Owed::Nothing => error.into(),
    }
}

/// Sends `writes` as one message. A stop seen once it has begun does not cut it:
/// each write keeps its own deadline, and all of them have [`STOP_CEILING`].
/// Nothing may be written on the connection after a failure.
#[cfg(any(
    feature = "jpeg-serial",
    feature = "ms9132",
    feature = "thermalright",
    feature = "thermaltake"
))]
pub(crate) fn send_message(
    writes: &[&[u8]],
    timeout: Timeout,
    context: RunContext<'_>,
    mut write: impl FnMut(&[u8], Timeout) -> Result<(), TransportError>,
) -> Result<(), PanelError> {
    let mut sent = 0;
    let mut left: usize = writes.iter().map(|data| data.len()).sum();
    let mut stopped = None;
    for data in writes {
        let now = context.clock.now();
        if context.stop.is_stopped() {
            stopped.get_or_insert(now);
        }
        let deadline = match stopped.filter(|_| sent > 0) {
            Some(since) => under_way(timeout, since, now).ok_or(PanelError::Unfinished(left))?,
            None => timeout,
        };
        write(data, deadline).map_err(|error| failed_write(error, sent, left))?;
        sent += data.len();
        left -= data.len();
    }
    Ok(())
}
