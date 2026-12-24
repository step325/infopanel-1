//! The pixels handed to `UpdateLayeredWindow`: premultiplied BGRA of the size of the
//! window, taken from the frame of the profile.

#![allow(clippy::unwrap_used)]

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_overlay::{OverlayError, compose};

fn frame(width: u32, height: u32, format: PixelFormat, alpha: AlphaType, data: &[u8]) -> Frame {
    Frame::new(width, height, format, alpha, data.to_vec()).unwrap()
}

/// Two pixels by two, each recognisable.
const SQUARE: [u8; 16] = [
    1, 2, 3, 4, 5, 6, 7, 8, //
    9, 10, 11, 12, 13, 14, 15, 16,
];

fn composed(source: &Frame, width: u32, height: u32) -> Vec<u8> {
    let mut out = vec![0xEE; (width * height * 4) as usize];
    compose(source, width, height, &mut out).unwrap();
    out
}

#[test]
fn a_premultiplied_frame_of_the_size_of_the_window_is_copied_as_it_is() {
    let source = frame(
        2,
        2,
        PixelFormat::Bgra8888,
        AlphaType::Premultiplied,
        &SQUARE,
    );
    assert_eq!(composed(&source, 2, 2), SQUARE);
}

#[test]
fn a_larger_window_is_completed_with_transparency() {
    let source = frame(
        2,
        2,
        PixelFormat::Bgra8888,
        AlphaType::Premultiplied,
        &SQUARE,
    );
    let out = composed(&source, 3, 3);
    let mut expected = Vec::new();
    expected.extend_from_slice(&SQUARE[..8]);
    expected.extend_from_slice(&[0; 4]);
    expected.extend_from_slice(&SQUARE[8..]);
    expected.extend_from_slice(&[0; 4]);
    expected.extend_from_slice(&[0; 12]);
    assert_eq!(out, expected);
}

#[test]
fn a_smaller_window_cuts_the_frame_from_its_corner() {
    let source = frame(
        2,
        2,
        PixelFormat::Bgra8888,
        AlphaType::Premultiplied,
        &SQUARE,
    );
    assert_eq!(composed(&source, 1, 2), [1, 2, 3, 4, 9, 10, 11, 12]);
    assert_eq!(composed(&source, 2, 1), SQUARE[..8]);
}

#[test]
fn red_and_blue_are_swapped_and_an_opaque_frame_gets_full_alpha() {
    let source = frame(2, 1, PixelFormat::Rgba8888, AlphaType::Opaque, &SQUARE[..8]);
    assert_eq!(composed(&source, 2, 1), [3, 2, 1, 255, 7, 6, 5, 255]);
    let premultiplied = frame(
        1,
        1,
        PixelFormat::Rgba8888,
        AlphaType::Premultiplied,
        &SQUARE[..4],
    );
    assert_eq!(composed(&premultiplied, 1, 1), [3, 2, 1, 4]);
}

#[test]
fn formats_without_four_channels_and_wrong_buffers_are_refused() {
    let rgb = frame(1, 1, PixelFormat::Rgb888, AlphaType::Opaque, &[1, 2, 3]);
    let mut out = [0; 4];
    let refused = compose(&rgb, 1, 1, &mut out);
    assert!(matches!(
        refused,
        Err(OverlayError::Format(PixelFormat::Rgb888))
    ));
    let source = frame(
        2,
        2,
        PixelFormat::Bgra8888,
        AlphaType::Premultiplied,
        &SQUARE,
    );
    let short = compose(&source, 2, 2, &mut out);
    assert!(matches!(
        short,
        Err(OverlayError::Buffer {
            expected: 16,
            actual: 4
        })
    ));
}
