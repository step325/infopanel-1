//! The framing of StreamJsonRpc's default message handler: an HTTP-like header with
//! `Content-Length`, an empty line, then that many bytes of UTF-8 JSON.

use std::io::{BufRead, Read, Write};

use crate::{Error, Result};

/// Largest message accepted.
pub const MAX_MESSAGE: usize = 64 * 1024 * 1024;

/// Largest header block accepted.
const MAX_HEADERS: u64 = 8 * 1024;

/// Bytes reserved before a message arrives, whatever length it declares.
const RESERVED: usize = 64 * 1024;

/// Writes one message with a single `write_all`, then flushes.
pub fn write_frame(writer: &mut impl Write, body: &[u8]) -> Result<()> {
    let mut frame = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    frame.extend_from_slice(body);
    writer.write_all(&frame)?;
    writer.flush()?;
    Ok(())
}

/// Reads one message; `None` when the stream ends between two messages.
pub fn read_frame(reader: &mut impl BufRead) -> Result<Option<Vec<u8>>> {
    let Some(length) = read_headers(reader)? else {
        return Ok(None);
    };
    if length > MAX_MESSAGE {
        return Err(Error::TooLarge(length));
    }
    let mut body = Vec::with_capacity(length.min(RESERVED));
    reader.take(length as u64).read_to_end(&mut body)?;
    if body.len() < length {
        return Err(Error::Framing("the stream ends inside a message"));
    }
    Ok(Some(body))
}

/// The length declared by the header block.
fn read_headers(reader: &mut impl BufRead) -> Result<Option<usize>> {
    let mut headers = reader.take(MAX_HEADERS);
    let mut length = None;
    let mut line = Vec::new();
    loop {
        line.clear();
        if headers.read_until(b'\n', &mut line)? == 0 && headers.limit() == MAX_HEADERS {
            return Ok(None);
        }
        let Some(content) = line.strip_suffix(b"\n") else {
            return Err(Error::Framing("header without an end"));
        };
        let content = content.trim_ascii();
        if content.is_empty() {
            return length.map(Some).ok_or(Error::Framing("no Content-Length"));
        }
        if let Some(value) = content_length(content)? {
            length = Some(value);
        }
    }
}

/// The value of a `Content-Length` line; `None` for any other header.
fn content_length(line: &[u8]) -> Result<Option<usize>> {
    let text = std::str::from_utf8(line).map_err(|_| Error::Framing("header is not text"))?;
    let (name, value) = text
        .split_once(':')
        .ok_or(Error::Framing("header without a colon"))?;
    if !name.eq_ignore_ascii_case("Content-Length") {
        return Ok(None);
    }
    let value = value.trim().parse();
    value
        .map(Some)
        .map_err(|_| Error::Framing("Content-Length is not a number"))
}
