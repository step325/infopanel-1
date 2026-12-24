//! Readers for the files written by `tools/oracle/frame` (observed values).

// Helpers of an integration test are test code; clippy.toml only covers #[test] bodies.
#![allow(clippy::expect_used, clippy::panic)]
#![allow(dead_code)]

use ip_frame::{AlphaType, Frame, PixelFormat};

/// The bytes of the line `name HEX` of an oracle file.
pub fn hex(file: &str, name: &str) -> Vec<u8> {
    let line = file
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
        .unwrap_or_else(|| panic!("missing oracle line {name}"));
    let digits = line.trim();
    (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).expect("hex digit"))
        .collect()
}

/// An opaque RGBA frame.
pub fn rgba(width: u32, height: u32, data: Vec<u8>) -> Frame {
    Frame::new(
        width,
        height,
        PixelFormat::Rgba8888,
        AlphaType::Opaque,
        data,
    )
    .expect("frame")
}

/// The 8x8 input picture of `pixels.txt`.
pub fn pattern() -> Frame {
    rgba(8, 8, hex(include_str!("../data/pixels.txt"), "input_rgba"))
}
