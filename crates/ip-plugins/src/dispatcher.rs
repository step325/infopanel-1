//! The reading side.

use std::io::{BufReader, Read, Write};
use std::sync::Arc;

use serde_json::value::RawValue;

use crate::client::Link;
use crate::message::{self, Envelope};
use crate::{Error, Notification, Result, framing};

/// Reads the host's messages. Dropping it closes the calls still waiting.
pub struct Dispatcher<R, W> {
    reader: BufReader<R>,
    link: Arc<Link<W>>,
}

impl<R: Read, W: Write> Dispatcher<R, W> {
    pub(crate) fn new(reader: BufReader<R>, link: Arc<Link<W>>) -> Self {
        Self { reader, link }
    }

    /// Reads up to the next notification, delivering the answers met on the way. `None`
    /// when the host closes the pipe. After an error that is not
    /// [fatal](Error::is_fatal) it can be called again.
    pub fn next_notification(&mut self) -> Result<Option<Notification>> {
        loop {
            let body = match framing::read_frame(&mut self.reader) {
                Ok(Some(body)) => body,
                end => {
                    self.link.calls.close();
                    return end.map(|_| None);
                }
            };
            if let Some(notification) = self.handle(&body)? {
                return Ok(Some(notification));
            }
        }
    }

    /// Reads until the pipe closes, giving `handle` each notification and each message that
    /// could not be decoded. `handle` must be quick: nothing is read while it runs.
    pub fn run(&mut self, mut handle: impl FnMut(Result<Notification>)) -> Result<()> {
        loop {
            match self.next_notification() {
                Ok(Some(notification)) => handle(Ok(notification)),
                Ok(None) => return Ok(()),
                Err(error) if error.is_fatal() => {
                    self.link.calls.close();
                    return Err(error);
                }
                Err(error) => handle(Err(error)),
            }
        }
    }

    fn handle(&self, body: &[u8]) -> Result<Option<Notification>> {
        let envelope: Envelope<'_> = serde_json::from_slice(body)?;
        let Some(method) = envelope.method.as_deref() else {
            self.deliver(&envelope);
            return Ok(None);
        };
        let params = envelope.params.map_or("[]", RawValue::get);
        let decoded = Notification::decode(method, params);
        // The host only sends notifications; a request still gets an answer.
        if let Some(id) = envelope.id {
            let reply = match decoded {
                Some(_) => message::accepted(id)?,
                None => message::unknown_method(id)?,
            };
            self.link.send(&reply)?;
        }
        decoded.transpose()
    }

    /// An answer to one of our calls; any other id is ignored.
    fn deliver(&self, envelope: &Envelope<'_>) {
        let Some(id) = envelope.id.and_then(|id| id.get().parse().ok()) else {
            return;
        };
        let answer = match &envelope.error {
            Some(failure) => Err(Error::Remote {
                code: failure.code,
                message: failure.message.clone(),
            }),
            None => RawValue::from_string(envelope.result.map_or("null", RawValue::get).to_owned())
                .map_err(Error::from),
        };
        self.link.calls.answer(id, answer);
    }
}

impl<R, W> Drop for Dispatcher<R, W> {
    fn drop(&mut self) {
        self.link.calls.close();
    }
}
