//! A deadline for the calls of the system that have none: they run on a thread
//! of their own, which is left behind if they do not return in time.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use crate::{Timeout, TransportError};

/// The longest a closing is waited for.
const CLOSING: Duration = Duration::from_secs(2);
const LATE: TransportError = TransportError::Timeout { transferred: 0 };

type Job<D> = Box<dyn FnOnce(&mut D) + Send>;

fn spawn(run: impl FnOnce() + Send + 'static) {
    // A thread that cannot start drops its channels: the caller then learns it.
    drop(
        thread::Builder::new()
            .name("ip-transport".to_owned())
            .spawn(run),
    );
}

/// The answer of a call, or none if the deadline passed first.
fn answer<T>(
    reply: &Receiver<Result<T, TransportError>>,
    limit: Duration,
) -> Option<Result<T, TransportError>> {
    let failed = || TransportError::System("the system call did not run".to_owned());
    match reply.recv_timeout(limit) {
        Ok(outcome) => Some(outcome),
        Err(RecvTimeoutError::Timeout) => None,
        Err(RecvTimeoutError::Disconnected) => Some(Err(failed())),
    }
}

/// Runs `job` with a deadline. Past it, `job` goes on alone and what it returns
/// is dropped.
pub fn within<T: Send + 'static>(
    timeout: Timeout,
    job: impl FnOnce() -> Result<T, TransportError> + Send + 'static,
) -> Result<T, TransportError> {
    let (send, reply) = channel();
    spawn(move || drop(send.send(job())));
    answer(&reply, timeout.as_duration()).unwrap_or(Err(LATE))
}

/// [`within`] for a call that needs something of its owner, which comes back
/// with the answer; past the deadline it is lost.
pub fn lend<D: Send + 'static, T: Send + 'static>(
    mut item: D,
    timeout: Timeout,
    job: impl FnOnce(&mut D) -> Result<T, TransportError> + Send + 'static,
) -> (Option<D>, Result<T, TransportError>) {
    match within(timeout, move || Ok((job(&mut item), item))) {
        Ok((outcome, item)) => (Some(item), outcome),
        Err(error) => (None, Err(error)),
    }
}

/// How long a call is waited for when its thread is given `margin` beyond the
/// deadline the system keeps: a sum that [`Timeout::MAX`] does not cut.
#[must_use]
pub const fn limit(timeout: Timeout, margin: Duration) -> Duration {
    timeout.as_duration().saturating_add(margin)
}

/// An open device whose every call has a deadline. One call past it and the
/// device is given up: what was under way may still be going on, so nothing else
/// is sent. It is closed when that call returns, if ever.
#[derive(Debug)]
pub struct Guarded<D> {
    jobs: Option<Sender<Job<D>>>,
    closed: Receiver<()>,
    late: bool,
    gone: bool,
}

impl<D: Send + 'static> Guarded<D> {
    /// Takes the device to its thread.
    #[must_use]
    pub fn new(mut device: D) -> Self {
        let (jobs, received) = channel::<Job<D>>();
        let (closing, closed) = channel();
        spawn(move || {
            for job in received {
                job(&mut device);
            }
            drop(device);
            // Nobody listens after a deadline.
            let _ = closing.send(());
        });
        Self {
            jobs: Some(jobs),
            closed,
            late: false,
            gone: false,
        }
    }

    /// Runs one call on the device.
    pub fn run<T: Send + 'static>(
        &mut self,
        timeout: Timeout,
        job: impl FnOnce(&mut D) -> Result<T, TransportError> + Send + 'static,
    ) -> Result<T, TransportError> {
        self.run_beyond(timeout, Duration::ZERO, job)
    }

    /// Runs one call that keeps `timeout` by itself, and waits for it `margin`
    /// longer.
    pub fn run_beyond<T: Send + 'static>(
        &mut self,
        timeout: Timeout,
        margin: Duration,
        job: impl FnOnce(&mut D) -> Result<T, TransportError> + Send + 'static,
    ) -> Result<T, TransportError> {
        let usable = !self.late && !self.gone;
        let jobs = self.jobs.as_ref().filter(|_| usable);
        let jobs = jobs.ok_or(TransportError::Disconnected)?;
        let (send, reply) = channel();
        let boxed: Job<D> = Box::new(move |device| drop(send.send(job(device))));
        jobs.send(boxed).map_err(|_| TransportError::Disconnected)?;
        let outcome = answer(&reply, limit(timeout, margin));
        self.late = outcome.is_none();
        self.gone = matches!(outcome, Some(Err(TransportError::Disconnected)));
        outcome.unwrap_or(Err(LATE))
    }
}

impl<D> Drop for Guarded<D> {
    fn drop(&mut self) {
        self.jobs = None;
        if !self.late {
            // Bounded: a port must be free before it is opened again.
            let _ = self.closed.recv_timeout(CLOSING);
        }
    }
}

/// Hands `data` to `write` piece after piece until all of it has left, within
/// one deadline; `write` says how much it took, zero when its own time ran out.
pub fn send_all(
    data: &[u8],
    timeout: Timeout,
    mut write: impl FnMut(&[u8], Timeout) -> Result<usize, TransportError>,
) -> Result<(), TransportError> {
    let started = Instant::now();
    let mut sent = 0;
    while sent < data.len() {
        let left = timeout.as_duration().saturating_sub(started.elapsed());
        let expired = TransportError::Timeout { transferred: sent };
        if left.is_zero() {
            return Err(expired);
        }
        let left = Timeout::from_millis(u32::try_from(left.as_millis()).unwrap_or(u32::MAX));
        match write(&data[sent..], left) {
            Ok(0) => return Err(expired),
            Ok(taken) => sent += taken,
            Err(TransportError::Timeout { transferred }) => {
                let transferred = sent + transferred;
                return Err(TransportError::Timeout { transferred });
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
