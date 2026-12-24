//! `SkiaJpegEncoder` against the files SkiaSharp writes for the same picture with the two
//! calls of the panel tasks (`tools/oracle/jpeg`, observed: both give the same bytes).

#![allow(clippy::unwrap_used)]

mod common;

use std::fs;

use common::data_in;
use ip_frame::{
    AlphaType, ByteLimit, ChromaSubsampling, Frame, JpegEncoder, JpegError, JpegSettings,
    PixelFormat, QualityDrop, encode_within,
};
use ip_render::SkiaJpegEncoder;

const WIDTH: u32 = 75;
const HEIGHT: u32 = 45;

/// The picture of the oracle, as premultiplied red, green, blue and alpha.
fn picture() -> Vec<[u8; 4]> {
    let mut pixels = Vec::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let alpha = if y < HEIGHT / 2 { 255 } else { 128 };
            let block = x > 20 && x < 40 && y > 10 && y < 30;
            let color = if block {
                [255, 0, 255]
            } else {
                [x * 3, y * 5, x * y % 256]
            };
            let [red, green, blue] = color.map(|channel| (channel * alpha / 255) as u8);
            pixels.push([red, green, blue, alpha as u8]);
        }
    }
    pixels
}

fn frame(format: PixelFormat) -> Frame {
    let bytes = |[r, g, b, a]: [u8; 4]| match format {
        PixelFormat::Bgra8888 => vec![b, g, r, a],
        PixelFormat::Rgb888 => vec![r, g, b],
        PixelFormat::Bgr888 => vec![b, g, r],
        _ => vec![r, g, b, a],
    };
    let data = picture().into_iter().flat_map(bytes).collect();
    Frame::new(WIDTH, HEIGHT, format, AlphaType::Premultiplied, data).unwrap()
}

fn oracle(name: &str) -> Vec<u8> {
    fs::read(data_in("jpeg", &format!("{name}.jpg"))).unwrap()
}

fn encode(format: PixelFormat, quality: u8) -> Vec<u8> {
    let settings = JpegSettings::new(quality);
    SkiaJpegEncoder.encode(&frame(format), settings).unwrap()
}

#[test]
fn the_files_are_those_of_the_original_observed() {
    for quality in [30, 80, 95] {
        let expected = oracle(&format!("rgba-{quality}"));
        assert_eq!(encode(PixelFormat::Rgba8888, quality), expected);
        let expected = oracle(&format!("bgra-{quality}"));
        assert_eq!(encode(PixelFormat::Bgra8888, quality), expected);
    }
}

/// Alpha is ignored, so the three channels alone give the same picture.
#[test]
fn frames_without_alpha_give_the_same_file() {
    let expected = oracle("rgba-80");
    assert_eq!(encode(PixelFormat::Rgb888, 80), expected);
    assert_eq!(encode(PixelFormat::Bgr888, 80), expected);
}

#[test]
fn quality_is_clamped_and_subsampling_is_followed() {
    let low = encode(PixelFormat::Rgba8888, 1);
    assert_eq!(encode(PixelFormat::Rgba8888, 0), low);
    let high = encode(PixelFormat::Rgba8888, 100);
    assert_eq!(encode(PixelFormat::Rgba8888, 200), high);
    // The sampling factors of the first component in the start of frame.
    let factors = |subsampling| {
        let settings = JpegSettings {
            quality: 80,
            subsampling,
        };
        let file = SkiaJpegEncoder
            .encode(&frame(PixelFormat::Rgba8888), settings)
            .unwrap();
        let start = file.windows(2).position(|pair| pair == [0xff, 0xc0]);
        file[start.unwrap() + 11]
    };
    assert_eq!(factors(ChromaSubsampling::Cs420), 0x22);
    assert_eq!(factors(ChromaSubsampling::Cs422), 0x21);
    assert_eq!(factors(ChromaSubsampling::Cs444), 0x11);
}

#[test]
fn other_formats_and_sizes_are_refused() {
    let small = Frame::black(2, 2, PixelFormat::Uyvy).unwrap();
    let refused = SkiaJpegEncoder.encode(&small, JpegSettings::new(80));
    assert_eq!(refused, Err(JpegError::Unsupported(PixelFormat::Uyvy)));
    let wide = Frame::black(65536, 1, PixelFormat::Rgba8888).unwrap();
    let refused = SkiaJpegEncoder.encode(&wide, JpegSettings::new(80));
    let size = JpegError::Dimensions {
        width: 65536,
        height: 1,
    };
    assert_eq!(refused, Err(size));
}

#[test]
fn the_drivers_can_use_it_to_stay_within_a_limit() {
    let encoder: &dyn JpegEncoder = &SkiaJpegEncoder;
    let limit = ByteLimit::new(oracle("rgba-80").len(), QualityDrop::Thermalright);
    let fitted = encode_within(
        encoder,
        &frame(PixelFormat::Rgba8888),
        JpegSettings::new(95),
        limit,
    )
    .unwrap();
    assert_eq!((fitted.quality, fitted.data), (80, oracle("rgba-80")));
}
