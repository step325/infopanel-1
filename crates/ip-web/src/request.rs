//! Reading the head of a request, within a size and a time.

use std::io::Read;
use std::net::TcpStream;
use std::time::{Duration, Instant};

use crate::host::Host;
use crate::limits::deadline;
use crate::response::Status;

/// The bounds of the original, observed with `tools/oracle/web`: the request line
/// with its CR LF, and apart from it the header lines, not counting the empty one
/// that ends them. A browser can send much: cookies are not kept apart by port, so
/// those of every other program on the same address arrive here too.
const MAX_LINE: usize = 8 * 1024;
const MAX_HEADER_BYTES: usize = 32 * 1024;
const MAX_HEADERS: usize = 100;
/// Bytes of the empty lines that may come ahead of a request. The original skips any
/// number of them (a deviation): here the buffer must not grow without end.
const MAX_BLANK: usize = 1024;

pub(crate) struct Request {
    pub(crate) method: String,
    pub(crate) target: String,
    pub(crate) host: Host,
    /// HTTP/1.0, which may leave `Host` out.
    pub(crate) old_protocol: bool,
    /// The connection ends after the response: asked by the client, or needed because
    /// a body follows, which is never read as a request.
    pub(crate) close: bool,
}

pub(crate) enum Incoming {
    Request(Request),
    /// Answered and then closed.
    Refused(Status),
    /// The client left, or took too long.
    Gone,
}

/// The next request of the connection. `buffer` keeps what arrived after it.
pub(crate) fn read(stream: &mut TcpStream, buffer: &mut Vec<u8>, timeout: Duration) -> Incoming {
    let deadline = deadline(timeout);
    loop {
        match parse(buffer) {
            Ok(Some((request, used))) => {
                if let Some(status) = oversized(&buffer[..used]) {
                    return Incoming::Refused(status);
                }
                buffer.drain(..used);
                return Incoming::Request(request);
            }
            Ok(None) => {
                if let Some(status) = oversized(buffer) {
                    return Incoming::Refused(status);
                }
            }
            Err(status) => return Incoming::Refused(status),
        }
        if receive(stream, buffer, deadline).is_none() {
            return Incoming::Gone;
        }
    }
}

/// Whether a head, whole or still arriving, is already larger than the original
/// takes. It measures the request line from its own start: the empty lines ahead of
/// it are skipped, and counted apart.
fn oversized(head: &[u8]) -> Option<Status> {
    let start = head.iter().position(|byte| !matches!(byte, b'\r' | b'\n'));
    let start = start.unwrap_or(head.len());
    if start > MAX_BLANK {
        return Some(Status::BadRequest);
    }
    let head = &head[start..];
    let end = head.iter().position(|&byte| byte == b'\n');
    let line = end.map_or(head.len(), |at| at + 1);
    if line > MAX_LINE {
        return Some(Status::UriTooLong);
    }
    let too_large = head.len() - line > MAX_HEADER_BYTES + b"\r\n".len();
    too_large.then_some(Status::HeadTooLarge)
}

fn receive(stream: &mut TcpStream, buffer: &mut Vec<u8>, deadline: Instant) -> Option<()> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return None;
    }
    stream.set_read_timeout(Some(left)).ok()?;
    let mut chunk = [0; 2048];
    let length = stream.read(&mut chunk).ok().filter(|&length| length > 0)?;
    buffer.extend_from_slice(&chunk[..length]);
    Some(())
}

/// A complete head and its length, None when more bytes are needed.
fn parse(buffer: &[u8]) -> Result<Option<(Request, usize)>, Status> {
    let mut headers = [httparse::EMPTY_HEADER; MAX_HEADERS];
    let mut head = httparse::Request::new(&mut headers);
    let used = match head.parse(buffer) {
        Ok(httparse::Status::Complete(used)) => used,
        Ok(httparse::Status::Partial) => return Ok(None),
        Err(httparse::Error::TooManyHeaders) => return Err(Status::HeadTooLarge),
        Err(_) => return Err(Status::BadRequest),
    };
    let (Some(method), Some(target), Some(version)) = (head.method, head.path, head.version) else {
        return Err(Status::BadRequest);
    };
    let request = Request {
        method: method.to_owned(),
        target: target.to_owned(),
        host: Host::of(head.headers),
        old_protocol: version == 0,
        close: version == 0 || head.headers.iter().any(ends_connection),
    };
    Ok(Some((request, used)))
}

fn ends_connection(header: &httparse::Header<'_>) -> bool {
    let value = header.value.trim_ascii();
    if header.name.eq_ignore_ascii_case("Connection") {
        let mut tokens = value.split(|&byte| byte == b',');
        return tokens.any(|token| token.trim_ascii().eq_ignore_ascii_case(b"close"));
    }
    if header.name.eq_ignore_ascii_case("Content-Length") {
        return value != b"0";
    }
    header.name.eq_ignore_ascii_case("Transfer-Encoding")
}
