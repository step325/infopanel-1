//! A response and its bytes on the wire.

use std::io::{self, ErrorKind, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::limits::deadline;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Status {
    Ok,
    BadRequest,
    Forbidden,
    NotFound,
    MethodNotAllowed,
    UriTooLong,
    HeadTooLarge,
    Failed,
    Unavailable,
}

impl Status {
    const fn line(self) -> &'static str {
        match self {
            Self::Ok => "200 OK",
            Self::BadRequest => "400 Bad Request",
            Self::Forbidden => "403 Forbidden",
            Self::NotFound => "404 Not Found",
            Self::MethodNotAllowed => "405 Method Not Allowed",
            Self::UriTooLong => "414 URI Too Long",
            Self::HeadTooLarge => "431 Request Header Fields Too Large",
            Self::Failed => "500 Internal Server Error",
            Self::Unavailable => "503 Service Unavailable",
        }
    }
}

/// The headers of the original, on every response. Nothing names the server or the
/// computer.
const NO_CACHE: &str = "Cache-Control: no-store, no-cache, must-revalidate, max-age=0\r\n\
    Pragma: no-cache\r\nExpires: -1\r\nVary: *\r\n";

pub(crate) struct Response {
    status: Status,
    content_type: Option<&'static str>,
    body: Arc<Vec<u8>>,
}

impl Response {
    pub(crate) fn empty(status: Status) -> Self {
        Self {
            status,
            content_type: None,
            body: Arc::default(),
        }
    }

    /// A refusal that says why.
    pub(crate) fn explained(status: Status, text: &str) -> Self {
        Self {
            status,
            content_type: Some("text/plain; charset=utf-8"),
            body: Arc::new(text.as_bytes().to_vec()),
        }
    }

    pub(crate) fn file(content_type: &'static str, body: Vec<u8>) -> Self {
        Self::shared(content_type, Arc::new(body))
    }

    pub(crate) fn shared(content_type: &'static str, body: Arc<Vec<u8>>) -> Self {
        Self {
            status: Status::Ok,
            content_type: Some(content_type),
            body,
        }
    }

    fn head(&self, close: bool) -> String {
        let mut head = format!("HTTP/1.1 {}\r\n{NO_CACHE}", self.status.line());
        if let Some(content_type) = self.content_type {
            head.push_str(&format!("Content-Type: {content_type}\r\n"));
        }
        if self.status == Status::MethodNotAllowed {
            head.push_str("Allow: GET, HEAD\r\n");
        }
        if close {
            head.push_str("Connection: close\r\n");
        }
        head.push_str(&format!("Content-Length: {}\r\n\r\n", self.body.len()));
        head
    }

    /// Writes within the time given as a whole, however slowly the client reads.
    pub(crate) fn send(
        &self,
        stream: &mut TcpStream,
        head_only: bool,
        close: bool,
        timeout: Duration,
    ) -> io::Result<()> {
        let deadline = deadline(timeout);
        write_before(stream, self.head(close).as_bytes(), deadline)?;
        if head_only {
            return Ok(());
        }
        write_before(stream, &self.body, deadline)
    }
}

fn write_before(stream: &mut TcpStream, mut bytes: &[u8], deadline: Instant) -> io::Result<()> {
    while !bytes.is_empty() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
        stream.set_write_timeout(Some(left))?;
        match stream.write(bytes) {
            Ok(0) => return Err(ErrorKind::WriteZero.into()),
            Ok(written) => bytes = &bytes[written..],
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
