//! Lines of a child process, with a limit on their length.

use std::io::{BufRead, BufReader, Read};

/// Longest line taken from the helper; a full catalog is a few hundred kilobytes.
pub(super) const MAX_LINE: usize = 4 * 1024 * 1024;

/// Calls `line` with each line of the stream, without its end, until the stream ends or
/// `line` returns `false`. Lines longer than `max` bytes are skipped whole.
pub(super) fn for_each_line(stream: impl Read, max: usize, mut line: impl FnMut(&[u8]) -> bool) {
    let mut reader = BufReader::new(stream);
    let mut buffer = Vec::new();
    let mut skipping = false;
    let limit = u64::try_from(max).unwrap_or(u64::MAX).saturating_add(1);
    loop {
        buffer.clear();
        match (&mut reader).take(limit).read_until(b'\n', &mut buffer) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let complete = buffer.ends_with(b"\n");
        let too_long = !complete && buffer.len() > max;
        if !skipping && !too_long && !line(buffer.trim_ascii_end()) {
            return;
        }
        skipping = !complete && (skipping || too_long);
    }
}
