//! What the helper answers, checked before anything is made of it.

use std::io::{BufRead, BufReader, Read};

use crate::protocol::{Header, Picture, Request};

/// The longest first line: numbers, or a reason.
const HEADER: u64 = 4096;

/// What came out of a helper.
pub(super) enum Answer {
    /// The picture asked for, whole and nothing after it.
    Drawn(Picture),
    /// The helper says why there is none.
    Refused(String),
    /// What no helper says.
    Wrong,
    /// The output ended before the answer did.
    Short,
}

/// Reads the answer to `request`. The pixels are not allocated before the header has
/// been found to declare no more than was asked for.
pub(super) fn read(output: impl Read, request: Request) -> Answer {
    let mut output = BufReader::new(output);
    let mut line = Vec::new();
    if (&mut output)
        .take(HEADER)
        .read_until(b'\n', &mut line)
        .is_err()
    {
        return Answer::Short;
    }
    if line.last() != Some(&b'\n') {
        return match line.len() as u64 {
            HEADER => Answer::Wrong,
            _ => Answer::Short,
        };
    }
    line.pop();
    let Ok(line) = std::str::from_utf8(&line) else {
        return Answer::Wrong;
    };
    if let Some(reason) = line.strip_prefix("error ") {
        return Answer::Refused(reason.to_owned());
    }
    match Header::parse(line, request) {
        Some(header) => pixels(&mut output, header),
        None => Answer::Wrong,
    }
}

/// Exactly the pixels of `header`, and then the end.
fn pixels(output: &mut impl Read, header: Header) -> Answer {
    let mut pixels = vec![0; header.length()];
    if output.read_exact(&mut pixels).is_err() {
        return Answer::Short;
    }
    match output.read(&mut [0]) {
        Ok(0) => Answer::Drawn(Picture {
            natural: header.natural,
            size: header.size,
            margins: header.margins,
            pixels,
        }),
        Ok(_) => Answer::Wrong,
        Err(_) => Answer::Short,
    }
}
