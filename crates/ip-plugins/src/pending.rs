//! The calls waiting for their answer.

use std::collections::HashMap;
use std::marker::PhantomData;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::value::RawValue;

use crate::{Error, Result};

/// The result of a call, still to be decoded.
pub(crate) type Answer = Result<Box<RawValue>>;

/// An answer and its place among those of the connection, from 1.
pub(crate) type Numbered = (u64, Answer);

/// StreamJsonRpc 2.24 numbers its first request 2.
const FIRST_ID: i64 = 2;

/// Locks even after a panic elsewhere: what is guarded is never left half written.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct State {
    sent: i64,
    answered: u64,
    waiting: HashMap<i64, Sender<Numbered>>,
    closed: bool,
}

/// Shared by the client, the dispatcher and each pending call.
#[derive(Clone, Default)]
pub(crate) struct Calls(Arc<Mutex<State>>);

impl Calls {
    /// The id and the channel of a new call.
    pub(crate) fn register(&self) -> Result<(i64, Receiver<Numbered>)> {
        let mut state = lock(&self.0);
        if state.closed {
            return Err(Error::Closed);
        }
        let id = FIRST_ID + state.sent;
        state.sent += 1;
        let (sender, receiver) = channel();
        state.waiting.insert(id, sender);
        Ok((id, receiver))
    }

    /// Hands an answer to its caller; dropped when nobody waits for it any more.
    pub(crate) fn answer(&self, id: i64, answer: Answer) {
        let mut state = lock(&self.0);
        if let Some(sender) = state.waiting.remove(&id) {
            state.answered += 1;
            // The caller may have dropped its `Pending`: nothing to do then.
            let _ = sender.send((state.answered, answer));
        }
    }

    pub(crate) fn forget(&self, id: i64) {
        lock(&self.0).waiting.remove(&id);
    }

    /// Fails every waiting call and every later one.
    pub(crate) fn close(&self) {
        let mut state = lock(&self.0);
        state.closed = true;
        state.waiting.clear();
    }
}

/// A call that has been sent. The answer arrives while the [`crate::Dispatcher`] reads.
#[must_use = "the answer says whether the call failed"]
pub struct Pending<T> {
    pub(crate) id: i64,
    pub(crate) calls: Calls,
    pub(crate) receiver: Receiver<Numbered>,
    /// The result to assume when the pipe closes instead of answering.
    pub(crate) if_closed: Option<&'static str>,
    pub(crate) result: PhantomData<T>,
}

impl<T: DeserializeOwned> Pending<T> {
    /// Waits for the answer. After a timeout a late answer is dropped.
    pub fn wait(self, timeout: Duration) -> Result<T> {
        match self.wait_or_keep(timeout) {
            Ok((_, answer)) => answer,
            Err(late) => {
                late.calls.forget(late.id);
                Err(Error::Timeout)
            }
        }
    }

    /// Like [`wait`](Self::wait), with the place of the answer (0 when the pipe closed
    /// instead), but an unanswered call is given back, still waiting.
    pub(crate) fn wait_or_keep(
        self,
        timeout: Duration,
    ) -> std::result::Result<(u64, Result<T>), Self> {
        let decode = |text: &str| Ok(serde_json::from_str(text)?);
        match self.receiver.recv_timeout(timeout) {
            Ok((order, answer)) => Ok((order, answer.and_then(|raw| decode(raw.get())))),
            Err(RecvTimeoutError::Disconnected) => {
                Ok((0, self.if_closed.ok_or(Error::Closed).and_then(decode)))
            }
            Err(RecvTimeoutError::Timeout) => Err(self),
        }
    }

    /// `true` if the host answered, `false` if it closed the pipe where that counts as done.
    pub(crate) fn wait_answered(self, timeout: Duration) -> Result<bool> {
        match self.receiver.recv_timeout(timeout) {
            Ok((_, answer)) => answer.map(|_| true),
            Err(RecvTimeoutError::Disconnected) if self.if_closed.is_some() => Ok(false),
            Err(RecvTimeoutError::Disconnected) => Err(Error::Closed),
            Err(RecvTimeoutError::Timeout) => Err(Error::Timeout),
        }
    }
}
