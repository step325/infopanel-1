//! The pure Rust encoder, read back with an independent decoder.

// Helpers of an integration test are test code; clippy.toml only covers #[test] bodies.
#![allow(clippy::expect_used)]

mod common;

use common::hex;
use ip_frame::{
    AlphaType, ByteLimit, ChromaSubsampling, Frame, JpegEncoder, JpegError, JpegSettings,
    PixelFormat, QualityDrop, RustJpegEncoder, encode_within,
};
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;

const JPEG: &str = include_str!("data/jpeg.txt");

fn solid(format: PixelFormat, alpha: AlphaType, pixel: &[u8]) -> Frame {
    Frame::new(16, 16, format, alpha, pixel.repeat(256)).expect("frame")
}

fn encode(frame: &Frame, settings: JpegSettings) -> Vec<u8> {
    RustJpegEncoder.encode(frame, settings).expect("encoding")
}

/// Red, green and blue of every pixel of a JPEG.
fn decode(jpeg: &[u8]) -> Vec<u8> {
    let mut decoder = JpegDecoder::new(ZCursor::new(jpeg));
    decoder.decode().expect("decoding")
}

/// Red, green and blue in the middle of the decoded picture.
fn center(jpeg: &[u8]) -> [u8; 3] {
    let pixels = decode(jpeg);
    let start = (8 * 16 + 8) * 3;
    [pixels[start], pixels[start + 1], pixels[start + 2]]
}

fn assert_close(actual: [u8; 3], expected: [u8; 3]) {
    let close = actual.iter().zip(expected).all(|(a, e)| a.abs_diff(e) <= 2);
    assert!(close, "{actual:?} instead of {expected:?}");
}

/// Sampling factors of the frame header, like the oracle prints them.
fn sampling(jpeg: &[u8]) -> String {
    let mut i = 2;
    while jpeg[i + 1] != 0xC0 {
        i += 2 + usize::from(u16::from_be_bytes([jpeg[i + 2], jpeg[i + 3]]));
    }
    let components = usize::from(jpeg[i + 9]);
    let factors = (0..components).map(|c| format!("{:02X}", jpeg[i + 11 + c * 3]));
    factors.collect::<Vec<_>>().join(" ")
}

#[test]
fn every_channel_order_keeps_its_colors() {
    let cases: [(PixelFormat, &[u8]); 4] = [
        (PixelFormat::Rgba8888, &[200, 100, 50, 255]),
        (PixelFormat::Bgra8888, &[50, 100, 200, 255]),
        (PixelFormat::Rgb888, &[200, 100, 50]),
        (PixelFormat::Bgr888, &[50, 100, 200]),
    ];
    for (format, pixel) in cases {
        let frame = solid(format, AlphaType::Opaque, pixel);
        assert_close(
            center(&encode(&frame, JpegSettings::new(100))),
            [200, 100, 50],
        );
    }
}

/// Observed: Skia ignores alpha and encodes the premultiplied channels.
#[test]
fn a_premultiplied_frame_is_encoded_as_skia_does() {
    let frame = solid(
        PixelFormat::Bgra8888,
        AlphaType::Premultiplied,
        &[25, 50, 100, 128],
    );
    assert!(JPEG.contains("skia_premul_bgr_25_50_100_a128 100 50 25"));
    assert_close(
        center(&encode(&frame, JpegSettings::new(100))),
        [100, 50, 25],
    );
}

/// Observed: Skia writes 4:2:0 at every quality, and so do the defaults here.
#[test]
fn the_default_sampling_is_the_one_of_skia() {
    let frame = solid(PixelFormat::Rgb888, AlphaType::Opaque, &[1, 2, 3]);
    for quality in [50, 90, 100] {
        let found = sampling(&encode(&frame, JpegSettings::new(quality)));
        assert!(
            JPEG.contains(&format!("skia_sampling {quality} {found}")),
            "{found}"
        );
    }
    let mut settings = JpegSettings::new(90);
    settings.subsampling = ChromaSubsampling::Cs422;
    assert_eq!(sampling(&encode(&frame, settings)), "21 11 11");
    settings.subsampling = ChromaSubsampling::Cs444;
    assert_eq!(sampling(&encode(&frame, settings)), "11 11 11");
}

/// Start of scan markers; entropy coded data cannot contain one.
fn scans(jpeg: &[u8]) -> usize {
    jpeg.windows(2).filter(|pair| pair == &[0xFF, 0xDA]).count()
}

/// Observed: Skia averages each 2x2 block of color. Keeping one pixel of the
/// four would turn these one pixel red columns gray.
#[test]
fn color_detail_survives_subsampling_as_in_skia() {
    let column = |i: u32| [if i % 2 == 1 { 255 } else { 0 }, 0, 0, 255];
    let data = (0..64 * 64).flat_map(column).collect();
    let frame = Frame::new(64, 64, PixelFormat::Rgba8888, AlphaType::Opaque, data).expect("frame");
    let ours = encode(&frame, JpegSettings::new(90));
    let skia = hex(JPEG, "skia_columns_q90");
    let pairs = decode(&ours).into_iter().zip(decode(&skia));
    let worst = pairs.map(|(a, b)| a.abs_diff(b)).max();
    assert!(worst <= Some(2), "largest difference {worst:?}");
    // A single interleaved scan, as Skia writes it.
    assert_eq!((scans(&ours), scans(&skia)), (1, 1));
}

/// The picture of `GradientSize` in the oracle.
fn gradient() -> Frame {
    let pixel = |i: u32| {
        let (x, y) = (i % 1920, i / 1920);
        let checker = (x / 32 + y / 32) % 2 * 255;
        [x * 255 / 1919, y * 255 / 461, checker, 255].map(|value| value as u8)
    };
    let data = (0..1920 * 462).flat_map(pixel).collect();
    Frame::new(1920, 462, PixelFormat::Rgba8888, AlphaType::Opaque, data).expect("frame")
}

/// Known deviation: Skia builds Huffman tables for the picture, this encoder
/// uses the standard ones, so near the byte limit it gives up quality earlier.
#[test]
fn a_limit_that_skia_meets_at_95_costs_a_quality_step_here() {
    let prefix = "skia_gradient_1920x462_q95_bytes ";
    let line = JPEG.lines().find_map(|line| line.strip_prefix(prefix));
    let skia: usize = line.expect("oracle line").parse().expect("size");
    let frame = gradient();
    let ours = encode(&frame, JpegSettings::new(95)).len();
    assert!(ours > skia, "{ours} against {skia}");
    let limit = ByteLimit::new(skia, QualityDrop::Thermalright);
    let fitted = encode_within(&RustJpegEncoder, &frame, JpegSettings::new(95), limit);
    assert_eq!(fitted.expect("a quality that fits").quality, 90);
}

#[test]
fn packed_and_oversized_frames_are_rejected() {
    let packed = Frame::black(2, 2, PixelFormat::Uyvy).expect("frame");
    let result = RustJpegEncoder.encode(&packed, JpegSettings::new(80));
    assert_eq!(result, Err(JpegError::Unsupported(PixelFormat::Uyvy)));
    let wide = Frame::black(65_536, 1, PixelFormat::Rgb888).expect("frame");
    let result = RustJpegEncoder.encode(&wide, JpegSettings::new(80));
    assert_eq!(
        result,
        Err(JpegError::Dimensions {
            width: 65_536,
            height: 1
        })
    );
}

/// Noise is the worst case: it must fit under the limit or fail, never exceed it.
#[test]
fn noise_never_exceeds_the_limit() {
    let mut state = 1u32;
    let noise = std::iter::repeat_with(|| {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (state >> 16) as u8
    });
    let data = noise.take(320 * 240 * 3).collect();
    let frame = Frame::new(320, 240, PixelFormat::Rgb888, AlphaType::Opaque, data).expect("frame");
    let limited = |max_bytes| {
        let limit = ByteLimit::new(max_bytes, QualityDrop::Jonsbo);
        encode_within(&RustJpegEncoder, &frame, JpegSettings::new(100), limit)
    };
    assert!(encode(&frame, JpegSettings::new(100)).len() > 60_000);
    let fitted = limited(60_000).expect("a quality that fits");
    assert!(fitted.data.len() <= 60_000 && fitted.quality < 100);
    assert!(matches!(
        limited(500),
        Err(JpegError::TooLarge { quality: 10, .. })
    ));
}
