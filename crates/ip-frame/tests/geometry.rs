//! Rotation, crop and tiles.

mod common;

use common::{hex, rgba};
use ip_frame::{Frame, FrameError, PixelFormat, Rect, Rotation};

const ROTATION: &str = include_str!("data/rotation.txt");

/// `EnsureBitmapSize` with a target that needs no scaling.
#[test]
fn rotations_are_clockwise_like_the_original() {
    let turns = [
        (0, Rotation::None),
        (90, Rotation::Deg90),
        (180, Rotation::Deg180),
        (270, Rotation::Deg270),
    ];
    for (width, height) in [(5, 3), (8, 6), (7, 7), (4, 9)] {
        let source = rgba(
            width,
            height,
            hex(ROTATION, &format!("input_{width}x{height}")),
        );
        for (degrees, rotation) in turns {
            let out = source.rotated(rotation).expect("rotation");
            let expected = hex(ROTATION, &format!("rotated_{width}x{height}_{degrees}"));
            assert_eq!(out.data(), expected, "{width}x{height} at {degrees}");
            let swapped = degrees == 90 || degrees == 270;
            let size = if swapped {
                (height, width)
            } else {
                (width, height)
            };
            assert_eq!((out.width(), out.height()), size);
        }
    }
}

#[test]
fn packed_565_pixels_rotate_as_pairs_and_uyvy_does_not_rotate() {
    let data = vec![1, 2, 3, 4];
    let row = Frame::new(
        2,
        1,
        PixelFormat::Rgb565Le,
        ip_frame::AlphaType::Opaque,
        data,
    );
    let out = row
        .expect("frame")
        .rotated(Rotation::Deg180)
        .expect("rotation");
    assert_eq!(out.data(), [3, 4, 1, 2]);
    let uyvy = Frame::black(2, 2, PixelFormat::Uyvy).expect("frame");
    let result = uyvy.rotated(Rotation::Deg90);
    assert_eq!(
        result.err(),
        Some(FrameError::Unsupported(PixelFormat::Uyvy))
    );
}

#[test]
fn a_crop_copies_the_rows_of_the_rectangle() {
    let data = (0..36).collect();
    let frame = Frame::new(4, 3, PixelFormat::Rgb888, ip_frame::AlphaType::Opaque, data);
    let frame = frame.expect("frame");
    let out = frame.crop(Rect::new(1, 1, 2, 2)).expect("crop");
    assert_eq!(out.data(), [15, 16, 17, 18, 19, 20, 27, 28, 29, 30, 31, 32]);
    assert_eq!(
        (out.width(), out.height(), out.format()),
        (2, 2, PixelFormat::Rgb888)
    );
}

#[test]
fn a_crop_outside_the_frame_is_an_error() {
    let frame = Frame::black(4, 3, PixelFormat::Rgb888).expect("frame");
    for rect in [
        Rect::new(3, 0, 2, 1),
        Rect::new(0, 3, 1, 1),
        Rect::new(0, 0, 0, 1),
    ] {
        assert_eq!(frame.crop(rect).err(), Some(FrameError::OutOfBounds(rect)));
    }
    let overflow = Rect::new(u32::MAX, 0, 2, 1);
    assert_eq!(
        frame.crop(overflow).err(),
        Some(FrameError::OutOfBounds(overflow))
    );
}

#[test]
fn uyvy_is_cropped_on_pixel_pairs_only() {
    let frame = Frame::black(4, 2, PixelFormat::Uyvy).expect("frame");
    assert_eq!(
        frame
            .crop(Rect::new(2, 1, 2, 1))
            .expect("crop")
            .data()
            .len(),
        4
    );
    let odd = Rect::new(1, 0, 2, 1);
    assert_eq!(frame.crop(odd).err(), Some(FrameError::OutOfBounds(odd)));
}

/// Deduced from the analysis (document 05, partial rectangle of revisions C/E).
#[test]
fn a_rectangle_splits_into_tiles_row_by_row() {
    let tiles: Vec<Rect> = Rect::new(32, 64, 128, 96).tiles(80, 80).collect();
    let expected = [
        Rect::new(32, 64, 80, 80),
        Rect::new(112, 64, 48, 80),
        Rect::new(32, 144, 80, 16),
        Rect::new(112, 144, 48, 16),
    ];
    assert_eq!(tiles, expected);
    assert_eq!(Rect::new(0, 0, 5, 5).tiles(0, 8).count(), 0);
}

#[test]
fn tiles_of_a_rectangle_at_the_end_of_the_range_do_not_overflow() {
    let area = Rect::new(u32::MAX, u32::MAX, 10, 10);
    assert_eq!(area.tiles(8, 8).count(), 4);
}
