//! Shared by the tests: the helper cargo built and documents long enough to be real.

#![allow(dead_code, clippy::unwrap_used)]

use ip_svg::{Plain, Reader};

pub fn reader() -> Reader {
    Reader::new(env!("CARGO_BIN_EXE_infopanel-svg").into())
}

/// A document of 20 by 20 around `body`.
pub fn document(body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         width=\"20\" height=\"20\">{body}</svg>"
    )
}

pub fn read(body: &str) -> Result<Plain, String> {
    reader().read(document(body).as_bytes())
}

pub const SQUARE: &str = "<rect width=\"20\" height=\"20\" fill=\"#0000ff\"/>";

/// The reader still works: an ordinary picture is read.
pub fn assert_reads_again() {
    let plain = read(SQUARE).unwrap();
    assert!(plain.document.contains("#0000ff"), "{}", plain.document);
}
