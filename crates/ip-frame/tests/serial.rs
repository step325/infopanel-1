//! The serial Turing library (the real DLL, run by the oracle) reading a
//! premultiplied BGRA picture: it gets unpremultiplied colors from Skia.

// Helpers of an integration test are test code; clippy.toml only covers #[test] bodies.
#![allow(clippy::expect_used)]

mod common;

use common::hex;
use ip_frame::{AlphaType, Dimming, Frame, FrameError, PixelFormat};

const SERIAL: &str = include_str!("data/serial.txt");

fn premultiplied() -> Frame {
    let data = hex(SERIAL, "input_bgra_premul");
    Frame::new(8, 4, PixelFormat::Bgra8888, AlphaType::Premultiplied, data).expect("frame")
}

/// Revision A takes `Rgb353` (little endian 565), C takes `Bgr888`, E `Bgra8888`.
#[test]
fn each_screen_revision_gets_the_bytes_of_its_buffer() {
    for (line, format) in [
        ("buffer_rgb353", PixelFormat::Rgb565Le),
        ("buffer_bgr353", PixelFormat::Rgb565Be),
        ("buffer_bgr888", PixelFormat::Bgr888),
        ("buffer_bgra8888", PixelFormat::Bgra8888),
    ] {
        let out = premultiplied().convert(format).expect("conversion");
        assert_eq!(out.data(), hex(SERIAL, line), "{line}");
        assert_eq!(out.alpha(), AlphaType::Opaque);
    }
    // Observed: the buffer class each revision of the library creates.
    for (revision, format) in [
        ("revision_a", PixelFormat::Rgb565Le),
        ("revision_c", PixelFormat::Bgr888),
        ("revision_e", PixelFormat::Bgra8888),
    ] {
        let prefix = format!("{revision} ScreenBuffer");
        let buffer = SERIAL.lines().find_map(|line| line.strip_prefix(&prefix));
        let line = format!("buffer_{}", buffer.expect(revision).to_lowercase());
        let out = premultiplied().convert(format).expect("conversion");
        assert_eq!(out.data(), hex(SERIAL, &line), "{revision}");
    }
}

/// Observed: a see-through background is stored as the same bytes on the
/// premultiplied surface of Turing and Lian Li and on the opaque one of the other
/// families, but the serial library reads different colors. So the frame must
/// declare the alpha type of the surface.
#[test]
fn the_alpha_type_decides_the_colors_of_a_see_through_background() {
    for argb in ["80FF0000", "40C08020"] {
        for (surface, alpha) in [
            ("premul", AlphaType::Premultiplied),
            ("opaque", AlphaType::Opaque),
        ] {
            let name = format!("background_{argb}_{surface}");
            let stored = hex(SERIAL, &name);
            let frame = Frame::new(1, 1, PixelFormat::Bgra8888, alpha, stored).expect("frame");
            let sent = frame.convert(PixelFormat::Bgr888).expect("conversion");
            assert_eq!(
                sent.data(),
                hex(SERIAL, &format!("{name}_bgr888")),
                "{name}"
            );
        }
    }
}

/// `SKBitmap.GetPixel` for every alpha and premultiplied value.
#[test]
fn unpremultiplying_matches_skia_on_every_value() {
    let table = include_bytes!("data/unpremultiply.bin");
    let mut expected = table.iter();
    for alpha in 0..=255u8 {
        let data: Vec<u8> = (0..=alpha).flat_map(|c| [c, c, c, alpha]).collect();
        let width = u32::from(alpha) + 1;
        let row = Frame::new(
            width,
            1,
            PixelFormat::Bgra8888,
            AlphaType::Premultiplied,
            data,
        );
        let out = row
            .expect("frame")
            .convert(PixelFormat::Rgb888)
            .expect("conversion");
        for pixel in out.data().as_chunks::<3>().0 {
            let value = *expected.next().expect("table entry");
            assert_eq!(*pixel, [value; 3], "alpha {alpha}");
        }
    }
    assert_eq!(expected.next(), None);
}

/// Deduced: no driver dims a premultiplied picture in software.
#[test]
fn a_premultiplied_frame_is_not_dimmed() {
    let mut frame = premultiplied();
    let result = frame.dim(Dimming::ColorMatrix, 50);
    assert_eq!(result.err(), Some(FrameError::NotOpaque));
}
