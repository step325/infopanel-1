//! Helpers of the tests: the recordings of `tools/oracle/plugin-wire` and an in-memory pipe.

#![allow(dead_code)] // each test binary uses its own part
#![allow(clippy::unwrap_used)]

use std::io::{self, Cursor, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ip_plugins::{Client, Dispatcher, Notification, connect};

/// Wait for an answer that is already there, or never will be.
pub const SOON: Duration = Duration::from_millis(200);

/// Bytes of one recording, for example `session.host`.
pub fn recording(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/data/{name}.bin", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).unwrap()
}

/// The app's side of the pipe: keeps what the client writes.
#[derive(Clone, Default)]
pub struct Sent(Arc<Mutex<Vec<u8>>>);

impl Sent {
    pub fn bytes(&self) -> Vec<u8> {
        self.0.lock().unwrap().clone()
    }

    pub fn text(&self) -> String {
        String::from_utf8(self.bytes()).unwrap()
    }
}

impl Write for Sent {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub type Ends = (Client<Sent>, Dispatcher<Cursor<Vec<u8>>, Sent>, Sent);

/// A client and its dispatcher, fed with the bytes the host is going to send.
pub fn ends(from_host: Vec<u8>) -> Ends {
    let sent = Sent::default();
    let (client, dispatcher) = connect(Cursor::new(from_host), sent.clone());
    (client, dispatcher, sent)
}

/// JSON bodies, each one framed.
pub fn framed(bodies: &[&str]) -> Vec<u8> {
    let frame = |body: &&str| format!("Content-Length: {}\r\n\r\n{body}", body.len());
    bodies.iter().map(frame).collect::<String>().into_bytes()
}

/// Every notification up to the end of the stream.
pub fn drain(dispatcher: &mut Dispatcher<Cursor<Vec<u8>>, Sent>) -> Vec<Notification> {
    std::iter::from_fn(|| dispatcher.next_notification().unwrap()).collect()
}
