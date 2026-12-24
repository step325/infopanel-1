//! Pixel conversions against the C# functions (values observed by the oracle).

// Helpers of an integration test are test code; clippy.toml only covers #[test] bodies.
#![allow(clippy::expect_used)]

mod common;

use common::{hex, pattern};
use ip_frame::{AlphaType, Dimming, Frame, FrameError, PixelFormat, Quantize};

const PIXELS: &str = include_str!("data/pixels.txt");

fn converted(frame: &Frame, format: PixelFormat) -> Vec<u8> {
    frame.convert(format).expect("conversion").into_data()
}

/// `ConvertRgba8888ToRgb565` of the Thermalright driver.
#[test]
fn rgb565_truncates_in_both_byte_orders() {
    let source = pattern();
    assert_eq!(
        converted(&source, PixelFormat::Rgb565Be),
        hex(PIXELS, "rgb565_be")
    );
    assert_eq!(
        converted(&source, PixelFormat::Rgb565Le),
        hex(PIXELS, "rgb565_le")
    );
}

/// At 100 the DS339 and VMAX-at-99 paths only reorder (and dim) the channels.
#[test]
fn bgr888_reorders_the_channels_and_rgb888_drops_alpha() {
    let source = pattern();
    assert_eq!(
        converted(&source, PixelFormat::Bgr888),
        hex(PIXELS, "ds339_bgr_100")
    );
    let rgb: Vec<u8> = source
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| p[..3].to_vec())
        .collect();
    assert_eq!(converted(&source, PixelFormat::Rgb888), rgb);
}

/// `ConvertToUyvy` of the Linux port.
#[test]
fn uyvy_uses_the_coefficients_of_the_linux_port() {
    let uyvy = pattern().convert(PixelFormat::Uyvy).expect("conversion");
    assert_eq!(uyvy.format(), PixelFormat::Uyvy);
    assert_eq!(uyvy.into_data(), hex(PIXELS, "uyvy_100"));
}

#[test]
fn every_dimmed_conversion_matches_its_driver() {
    for brightness in [100u8, 99, 75, 50, 33, 1, 0] {
        let dimmed = |rule, format| {
            let mut frame = pattern();
            frame.dim(rule, brightness).expect("dimming");
            converted(&frame, format)
        };
        let ds339 = dimmed(Dimming::Truncate, PixelFormat::Bgr888);
        assert_eq!(
            ds339,
            hex(PIXELS, &format!("ds339_bgr_{brightness}")),
            "{brightness}"
        );
        let vmax = dimmed(Dimming::UpTo99, PixelFormat::Bgr888);
        assert_eq!(
            vmax,
            hex(PIXELS, &format!("vmax_bgr_{brightness}")),
            "{brightness}"
        );
        let uyvy = dimmed(Dimming::Shift8, PixelFormat::Uyvy);
        assert_eq!(
            uyvy,
            hex(PIXELS, &format!("uyvy_{brightness}")),
            "{brightness}"
        );
        let matrix = dimmed(Dimming::ColorMatrix, PixelFormat::Rgba8888);
        assert_eq!(
            matrix,
            hex(PIXELS, &format!("matrix_rgba_{brightness}")),
            "{brightness}"
        );
    }
}

/// Skia writing on an RGB565 surface (the BeadaPanel path) rounds to nearest.
#[test]
fn rgb565_can_quantize_like_skia() {
    let table = include_bytes!("data/skia_565.bin");
    let ramps: Vec<u8> = (0..3)
        .flat_map(|channel| (0..=255u8).map(move |v| (channel, v)))
        .flat_map(|(channel, v)| {
            let mut pixel = [0, 0, 0, 255];
            pixel[channel] = v;
            pixel
        })
        .collect();
    let source = common::rgba(256, 3, ramps);
    let nearest = source.convert_quantized(PixelFormat::Rgb565Le, Quantize::Nearest);
    assert_eq!(nearest.expect("conversion").data(), table);
}

#[test]
fn bgra_input_gives_the_same_colors_as_rgba_input() {
    let bgra = converted(&pattern(), PixelFormat::Bgra8888);
    let source = Frame::new(8, 8, PixelFormat::Bgra8888, AlphaType::Opaque, bgra).expect("frame");
    assert_eq!(
        converted(&source, PixelFormat::Rgb565Be),
        hex(PIXELS, "rgb565_be")
    );
    assert_eq!(
        converted(&source, PixelFormat::Rgba8888),
        pattern().into_data()
    );
}

/// Only full color frames can be converted; the same format is returned as is.
#[test]
fn packed_frames_cannot_be_converted_back() {
    let packed = pattern()
        .convert(PixelFormat::Rgb565Le)
        .expect("conversion");
    assert_eq!(converted(&packed, PixelFormat::Rgb565Le), packed.data());
    assert_eq!(
        packed.convert(PixelFormat::Bgr888).err(),
        Some(FrameError::Unsupported(PixelFormat::Rgb565Le))
    );
}
