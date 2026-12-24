//! Software brightness on every channel value.

mod common;

use ip_frame::{Dimming, Frame, FrameError, PixelFormat};

fn ramp() -> Frame {
    let data = (0..=255u8).flat_map(|v| [v, v, v, 255]).collect();
    common::rgba(256, 1, data)
}

fn channel(frame: &Frame, index: usize) -> Vec<u8> {
    frame
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| p[index])
        .collect()
}

/// The Skia color matrix of `ApplyBrightness`, observed for 0..=99.
#[test]
fn the_color_matrix_matches_skia_on_every_value() {
    let table = include_bytes!("data/color_matrix.bin");
    for (brightness, expected) in (0u8..100).zip(table.as_chunks::<256>().0) {
        let mut frame = ramp();
        frame
            .dim(Dimming::ColorMatrix, brightness)
            .expect("dimming");
        for index in 0..3 {
            assert_eq!(
                channel(&frame, index),
                expected.as_slice(),
                "brightness {brightness}"
            );
        }
        assert_eq!(channel(&frame, 3), [255; 256]);
    }
}

/// The drivers skip the work at 100; the VMAX one is capped at 99 (white 252).
#[test]
fn full_brightness_changes_only_the_vmax_picture() {
    for rule in [Dimming::ColorMatrix, Dimming::Truncate, Dimming::Shift8] {
        let mut frame = ramp();
        let version = frame.version();
        frame.dim(rule, 100).expect("dimming");
        frame.dim(rule, 255).expect("dimming");
        assert_eq!((frame.version(), channel(&frame, 0)[255]), (version, 255));
    }
    let mut frame = ramp();
    let version = frame.version();
    frame.dim(Dimming::UpTo99, 100).expect("dimming");
    assert_eq!(channel(&frame, 0)[255], 252);
    assert!(frame.version() > version);
}

#[test]
fn packed_frames_are_not_dimmed() {
    let mut frame = Frame::black(2, 1, PixelFormat::Uyvy).expect("frame");
    let result = frame.dim(Dimming::Truncate, 50);
    assert_eq!(
        result.err(),
        Some(FrameError::Unsupported(PixelFormat::Uyvy))
    );
}
