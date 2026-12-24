//! The quality loops against the C# ones, and the hard byte limit.

// Helpers of an integration test are test code; clippy.toml only covers #[test] bodies.
#![allow(clippy::expect_used)]

use std::cell::RefCell;

use ip_frame::{
    ByteLimit, ChromaSubsampling, Frame, JpegEncoder, JpegError, JpegSettings, PixelFormat,
    QualityDrop, encode_within,
};

const LIMIT: usize = 10;

/// Output fits only at quality `<= fits_at`, like the fake encoder of the oracle.
struct Fake {
    fits_at: u8,
    tried: RefCell<Vec<u8>>,
}

impl JpegEncoder for Fake {
    fn encode(&self, _: &Frame, settings: JpegSettings) -> Result<Vec<u8>, JpegError> {
        assert_eq!(settings.subsampling, ChromaSubsampling::Cs420);
        self.tried.borrow_mut().push(settings.quality);
        let size = if settings.quality <= self.fits_at {
            LIMIT
        } else {
            LIMIT + 1
        };
        Ok(vec![0; size])
    }
}

fn run(start: u8, fits_at: u8, drop: QualityDrop) -> (Result<u8, JpegError>, Vec<u8>) {
    let fake = Fake {
        fits_at,
        tried: RefCell::new(Vec::new()),
    };
    let frame = Frame::black(2, 2, PixelFormat::Rgba8888).expect("frame");
    let limit = ByteLimit::new(LIMIT, drop);
    let result = encode_within(&fake, &frame, JpegSettings::new(start), limit);
    let result = result.map(|jpeg| {
        assert!(jpeg.data.len() <= LIMIT);
        jpeg.quality
    });
    (result, fake.tried.into_inner())
}

/// Same attempts as the C# while it keeps to its own floor; where it would send
/// an oversized picture we go on lower, and never return one.
#[test]
fn attempts_follow_the_drivers_and_then_go_below_their_floor() {
    for line in include_str!("data/jpeg.txt").lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let drop = match words[0] {
            "jonsbo" => QualityDrop::Jonsbo,
            "thermalright" => QualityDrop::Thermalright,
            _ => continue,
        };
        let start: u8 = words[1].parse().expect("start");
        let fits_at: u8 = words[2].parse().expect("fits");
        let original: Vec<u8> = words[3].split(',').map(|q| q.parse().expect("q")).collect();
        let (result, tried) = run(start, fits_at, drop);
        assert_eq!(&tried[..original.len()], original, "{line}");
        let last = *original.last().expect("attempt");
        if last <= fits_at {
            assert_eq!((result, tried.len()), (Ok(last), original.len()), "{line}");
        } else if let Ok(quality) = result {
            assert!(quality <= fits_at && quality < last, "{line}");
        }
    }
}

#[test]
fn the_extra_attempts_stop_at_the_lowest_quality() {
    let (result, tried) = run(80, 0, QualityDrop::Jonsbo);
    assert_eq!(tried, [80, 65, 50, 35, 30, 15, 10]);
    let expected = JpegError::TooLarge {
        max_bytes: LIMIT,
        size: LIMIT + 1,
        quality: 10,
    };
    assert_eq!(result, Err(expected));
    let (_, tried) = run(60, 0, QualityDrop::Thermalright);
    assert_eq!(tried, [60, 55, 50, 45, 40, 35, 30, 25, 20, 15, 10]);
}

#[test]
fn the_requested_quality_is_clamped_to_the_jpeg_range() {
    assert_eq!(run(0, 100, QualityDrop::Jonsbo).1, [1]);
    assert_eq!(run(255, 100, QualityDrop::Jonsbo).1, [100]);
    let (result, tried) = run(5, 0, QualityDrop::Thermalright);
    assert_eq!(tried, [5]);
    assert!(matches!(
        result,
        Err(JpegError::TooLarge { quality: 5, .. })
    ));
}
