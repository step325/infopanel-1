//! A one way pipe in memory.

use std::io::{self, Read, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

/// The writing end; dropping it ends the stream.
pub(super) struct Writer(Sender<Vec<u8>>);

impl Write for Writer {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let sent = self.0.send(data.to_vec());
        sent.map_err(|_| io::Error::from(io::ErrorKind::BrokenPipe))?;
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The reading end.
pub(super) struct Reader {
    chunks: Receiver<Vec<u8>>,
    held: io::Cursor<Vec<u8>>,
    /// Longest wait for the next bytes; `None` waits for as long as the writer lives.
    patience: Option<Duration>,
}

impl Read for Reader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        loop {
            let read = self.held.read(buffer)?;
            if read > 0 || buffer.is_empty() {
                return Ok(read);
            }
            let next = match self.patience {
                Some(patience) => self.chunks.recv_timeout(patience),
                None => self.chunks.recv().map_err(RecvTimeoutError::from),
            };
            match next {
                Ok(chunk) => self.held = io::Cursor::new(chunk),
                Err(RecvTimeoutError::Disconnected) => return Ok(0),
                Err(RecvTimeoutError::Timeout) => return Err(io::ErrorKind::TimedOut.into()),
            }
        }
    }
}

pub(super) fn one_way(patience: Option<Duration>) -> (Writer, Reader) {
    let (sender, chunks) = channel();
    let held = io::Cursor::new(Vec::new());
    let reader = Reader {
        chunks,
        held,
        patience,
    };
    (Writer(sender), reader)
}
