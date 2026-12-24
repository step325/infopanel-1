//! Shared by the tests: the helper cargo built, documents long enough to be real and the
//! pixels of what comes back.

#![allow(dead_code, clippy::unwrap_used)]

use std::time::Duration;

use ip_svg::{Picture, Reader, Request};

/// Blue, green, red, alpha, as the pictures hold them.
pub const BLUE: [u8; 4] = [255, 0, 0, 255];
pub const RED: [u8; 4] = [0, 0, 255, 255];
pub const GREEN: [u8; 4] = [0, 255, 0, 255];
pub const CLEAR: [u8; 4] = [0, 0, 0, 0];

/// A reader with time to spare: the tests run a debug helper on a loaded machine.
pub fn reader() -> Reader {
    let helper = env!("CARGO_BIN_EXE_infopanel-svg");
    Reader::new(helper.into()).with_limit(Duration::from_secs(60))
}

/// A document of 20 by 20 around `body`.
pub fn document(body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" \
         width=\"20\" height=\"20\">{body}</svg>"
    )
}

/// The document of `body` drawn at its natural size.
pub fn draw(body: &str) -> Result<Picture, String> {
    reader().draw(document(body).as_bytes(), Request::Natural)
}

/// The pixel at a place of the box, which is negative left of it or above it.
pub fn pixel(picture: &Picture, x: i32, y: i32) -> [u8; 4] {
    let [left, top, ..] = picture.margins;
    let (width, height) = (picture.width() as i32, picture.height() as i32);
    let (x, y) = (x + left as i32, y + top as i32);
    assert!(x >= 0 && x < width && y >= 0 && y < height, "({x}, {y})");
    let at = (y * width + x) as usize * 4;
    let data = &picture.pixels;
    [data[at], data[at + 1], data[at + 2], data[at + 3]]
}

pub const SQUARE: &str = "<rect width=\"20\" height=\"20\" fill=\"#0000ff\"/>";

/// The reader still works: an ordinary picture is drawn.
pub fn assert_draws_again() {
    assert_eq!(pixel(&draw(SQUARE).unwrap(), 10, 10), BLUE);
}

pub fn base64(bytes: &[u8]) -> String {
    const SET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::new();
    for chunk in bytes.chunks(3) {
        let mut three = [0; 3];
        three[..chunk.len()].copy_from_slice(chunk);
        let bits = u32::from_be_bytes([0, three[0], three[1], three[2]]);
        for i in 0..4 {
            let shown = i <= chunk.len();
            let index = (bits >> (18 - 6 * i)) & 63;
            text.push(if shown {
                char::from(SET[index as usize])
            } else {
                '='
            });
        }
    }
    text
}

/// Peak resident memory of this process, in KiB.
#[cfg(target_os = "linux")]
pub fn peak() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status
        .lines()
        .find(|line| line.starts_with("VmHWM:"))
        .unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}
