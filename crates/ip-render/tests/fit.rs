//! The fit of a frame to the size and rotation of a panel against what
//! `tools/oracle/fit` gets from the original `EnsureBitmapSize`.

#![allow(clippy::unwrap_used, clippy::print_stdout)]

mod common;

use common::{Budget, mismatch, number, rows_in};
use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};
use ip_render::{Pixels, decode_picture, fit_to_panel};

/// The picture of the oracle: a gradient, half of its squares translucent, with a white
/// rim.
fn source(width: u32, height: u32) -> Frame {
    let mut data = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let rim = x == 0 || y == 0 || x == width - 1 || y == height - 1;
            let a = if rim || (x / 8 + y / 8) % 2 == 0 {
                255
            } else {
                60 + x * 2 % 190
            };
            let color = if rim {
                [255; 3]
            } else {
                [x * 3 % 256, y * 5 % 256, (x + y) * 7 % 256]
            };
            data.extend(color.map(|channel| (channel * a / 255) as u8));
            data.push(a as u8);
        }
    }
    let format = PixelFormat::Bgra8888;
    Frame::new(width, height, format, AlphaType::Premultiplied, data).unwrap()
}

#[test]
fn every_case_looks_like_the_oracle_observed() {
    let mut failed = Vec::new();
    for row in rows_in("fit", "cases.tsv") {
        let name = &row[0];
        let frame = source(number(&row[1]), number(&row[2]));
        let (width, height) = (number(&row[3]), number(&row[4]));
        let rotation = match row[5].as_str() {
            "0" => Rotation::None,
            "90" => Rotation::Deg90,
            "180" => Rotation::Deg180,
            _ => Rotation::Deg270,
        };
        let alpha = match row[6].as_str() {
            "opaque" => AlphaType::Opaque,
            _ => AlphaType::Premultiplied,
        };
        let fitted = fit_to_panel(&frame, width, height, rotation, alpha).unwrap();
        assert_eq!((fitted.width(), fitted.height()), (width, height), "{name}");
        assert_eq!(fitted.alpha(), alpha, "{name}");
        // The two builds of Skia round the linear filter of a reduction differently; the
        // budget is what was measured plus a fifth.
        let (pixels, max_delta) = if name == "down" { (420, 18) } else { (0, 2) };
        let budget = Budget { pixels, max_delta };
        let actual = Pixels::from_frame(&fitted).unwrap();
        failed.extend(mismatch("fit", name, &actual, budget));
    }
    assert!(failed.is_empty(), "cases that differ: {failed:?}");
}

#[test]
fn a_frame_of_the_size_of_the_panel_is_copied_as_it_is() {
    let frame = source(16, 8);
    let same = fit_to_panel(&frame, 16, 8, Rotation::None, AlphaType::Premultiplied).unwrap();
    assert_eq!(same.data(), frame.data());
    let opaque = fit_to_panel(&frame, 16, 8, Rotation::None, AlphaType::Opaque).unwrap();
    for (was, is) in frame.data().chunks(4).zip(opaque.data().chunks(4)) {
        assert_eq!(is, [was[0], was[1], was[2], 255]);
    }
}

#[test]
fn a_panel_without_pixels_and_a_frame_of_another_format_are_refused() {
    let frame = source(16, 8);
    let premultiplied = AlphaType::Premultiplied;
    assert!(fit_to_panel(&frame, 0, 8, Rotation::None, premultiplied).is_err());
    assert!(fit_to_panel(&frame, 100_000, 100_000, Rotation::None, premultiplied).is_err());
    let other = Frame::black(16, 8, PixelFormat::Rgb565Le).unwrap();
    assert!(fit_to_panel(&other, 16, 8, Rotation::None, premultiplied).is_err());
}

/// A 2 x 1 PNG: (200, 100, 50) at half alpha, then a transparent pixel.
const TWO_PIXELS: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0xf4, 0x22, 0x7f,
    0x8a, 0x00, 0x00, 0x00, 0x11, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x38, 0x91, 0x62, 0xd4,
    0xc0, 0x25, 0x22, 0xc7, 0x00, 0x00, 0x0d, 0x51, 0x02, 0x1b, 0xcf, 0xa8, 0xbc, 0x2b, 0x00, 0x00,
    0x00, 0x00, 0x49, 0x45, 0x4e, 0x44,
];

/// The masks of the Thermalright panels are pictures of the program, decoded as
/// `SKBitmap.Decode` does: premultiplied.
#[test]
fn a_picture_of_the_program_is_decoded_premultiplied() {
    let mut png = TWO_PIXELS.to_vec();
    png.extend_from_slice(&[0xae, 0x42, 0x60, 0x82]);
    let frame = decode_picture(&png).unwrap();
    assert_eq!((frame.width(), frame.height()), (2, 1));
    assert_eq!(frame.format(), PixelFormat::Rgba8888);
    assert_eq!(frame.alpha(), AlphaType::Premultiplied);
    assert_eq!(frame.data(), [100, 50, 25, 128, 0, 0, 0, 0]);
    assert!(decode_picture(b"not a picture").is_err());
}
