//! A premultiplied picture drawn over an opaque one, like the display mask of
//! the Thermalright driver (`SKCanvas.DrawBitmap` at the origin).

// Helpers of an integration test are test code; clippy.toml only covers #[test] bodies.
#![allow(clippy::expect_used)]

mod common;

use common::{hex, pattern, rgba};
use ip_frame::{AlphaType, Frame, FrameError, PixelFormat};

const OVERLAY: &str = include_str!("data/overlay.txt");
const TABLE: &[u8] = include_bytes!("data/overlay.bin");

fn premultiplied(width: u32, height: u32, format: PixelFormat, data: Vec<u8>) -> Frame {
    Frame::new(width, height, format, AlphaType::Premultiplied, data).expect("frame")
}

/// A 256x256 buffer with four bytes per pixel, from the column and the row.
fn square(pixel: impl Fn(u8, u8) -> [u8; 4]) -> Vec<u8> {
    let rows = (0..=255u8).flat_map(|y| (0..=255u8).map(move |x| (x, y)));
    rows.flat_map(|(x, y)| pixel(x, y)).collect()
}

/// Observed: every alpha (rows) over every value of the picture (columns), with
/// a source color added whole. The C# case is a BGRA mask over an RGBA picture.
#[test]
fn every_alpha_over_every_value_matches_skia() {
    assert!(OVERLAY.contains("mismatches Bgra8888 over Rgba8888 0"));
    for color in [0, 1, 128, 255u8] {
        let top = square(|_, a| [color.min(a) / 2, color.min(a), color.min(a), a]);
        let top = premultiplied(256, 256, PixelFormat::Bgra8888, top);
        let mut picture = rgba(256, 256, square(|d, _| [d, 255 - d, d, 255]));
        picture.overlay(&top).expect("overlay");
        for (i, out) in picture.data().as_chunks::<4>().0.iter().enumerate() {
            let (d, a) = (i % 256, i / 256);
            let source = color.min(a as u8);
            let below = |value: usize| TABLE[a * 256 + value];
            let expected = [
                source + below(d),
                source + below(255 - d),
                source / 2 + below(d),
                255,
            ];
            assert_eq!(*out, expected, "color {color} alpha {a} over {d}");
        }
    }
}

/// Observed: a window on the rounded edge of two masks of Resources/Overlays.
#[test]
fn the_real_masks_are_drawn_as_skia_does() {
    for name in ["left", "all"] {
        let line = |part: &str| hex(OVERLAY, &format!("mask_{name}_{part}"));
        let top = premultiplied(16, 16, PixelFormat::Bgra8888, line("top"));
        let mut picture = rgba(16, 16, line("before"));
        picture.overlay(&top).expect("overlay");
        assert_eq!(picture.data(), line("after"), "{name}");
    }
}

/// Observed: an overlay wider and shorter than the picture. The 90 and 270
/// degree masks are 720x1600 over a 1600x720 picture.
#[test]
fn the_overlay_is_cut_at_the_edges() {
    let data = hex(OVERLAY, "clip_top_bgra");
    let top = premultiplied(6, 2, PixelFormat::Bgra8888, data);
    let mut picture = rgba(4, 4, hex(OVERLAY, "clip_before_rgba"));
    let version = picture.version();
    picture.overlay(&top).expect("overlay");
    assert_eq!(picture.data(), hex(OVERLAY, "clip_after_rgba"));
    assert_ne!(picture.version(), version);
}

/// Deduced: the colors follow the channel order of each frame.
#[test]
fn the_channel_order_of_both_frames_is_respected() {
    let top = premultiplied(1, 1, PixelFormat::Rgba8888, vec![200, 100, 50, 255]);
    let mut picture = Frame::black(1, 1, PixelFormat::Bgr888).expect("frame");
    picture.overlay(&top).expect("overlay");
    assert_eq!(picture.data(), [50, 100, 200]);
}

/// Deduced: only a premultiplied picture with alpha goes over an opaque one.
#[test]
fn frames_that_cannot_be_combined_are_rejected() {
    let top = premultiplied(8, 8, PixelFormat::Bgra8888, vec![0; 256]);
    let mut packed = Frame::black(8, 8, PixelFormat::Rgb565Le).expect("frame");
    let unsupported = FrameError::Unsupported(PixelFormat::Rgb565Le);
    assert_eq!(packed.overlay(&top), Err(unsupported));
    let mut picture = pattern();
    let flat = Frame::black(8, 8, PixelFormat::Rgb888).expect("frame");
    let unsupported = FrameError::Unsupported(PixelFormat::Rgb888);
    assert_eq!(picture.overlay(&flat), Err(unsupported));
    let opaque = Frame::black(8, 8, PixelFormat::Rgba8888).expect("frame");
    assert_eq!(picture.overlay(&opaque), Err(FrameError::NotPremultiplied));
    let mut translucent = top.clone();
    assert_eq!(translucent.overlay(&top), Err(FrameError::NotOpaque));
}
