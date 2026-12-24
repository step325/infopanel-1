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

/// StreamJsonRpc 2.24 numbers its first request 2.
const FIRST_ID: i64 = 2;

/// Locks even after a panic elsewhere: what is guarded is never left half written.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct State {
    sent: i64,
    waiting: HashMap<i64, Sender<Answer>>,
    closed: bool,
}

/// Shared by the client, the dispatcher and each pending call.
#[derive(Clone, Default)]
pub(crate) struct Calls(Arc<Mutex<State>>);

impl Calls {
    /// The id and the channel of a new call.
    pub(crate) fn register(&self) -> Result<(i64, Receiver<Answer>)> {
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
        if let Some(sender) = lock(&self.0).waiting.remove(&id) {
            // The caller may have dropped its `Pending`: nothing to do then.
            let _ = sender.send(answer);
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
    pub(crate) receiver: Receiver<Answer>,
    /// The result to assume when the pipe closes instead of answering.
    pub(crate) if_closed: Option<&'static str>,
    pub(crate) result: PhantomData<T>,
}

impl<T: DeserializeOwned> Pending<T> {
    /// Waits for the answer. After a timeout a late answer is dropped.
    pub fn wait(self, timeout: Duration) -> Result<T> {
        let text = match self.receiver.recv_timeout(timeout) {
            Ok(answer) => return Ok(serde_json::from_str(answer?.get())?),
            Err(RecvTimeoutError::Disconnected) => self.if_closed.ok_or(Error::Closed)?,
            Err(RecvTimeoutError::Timeout) => {
                self.calls.forget(self.id);
                return Err(Error::Timeout);
            }
        };
        Ok(serde_json::from_str(text)?)
    }
}
