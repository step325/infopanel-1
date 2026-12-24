//! The picture of a Thermalright frame: the hard limit of 400,000 bytes,
//! brightness, mask and the work done ahead. The nearest, `des_images.rs`,
//! holds another limit for another family. The limit and the quality steps are
//! those of `TDT:201-218`; going on below quality 50 and never sending a larger
//! file is our correction.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use std::sync::Arc;
use std::sync::atomic::Ordering;

use ip_frame::{AlphaType, Frame, JpegError, PixelFormat, Rotation};
use ip_panels::thermalright::{MAX_JPEG_BYTES, MaskOverlays};
use ip_panels::{PanelDriver, PanelError, PanelSession, PanelSettings};
use tr::{Bench, fitting, frame, model};

/// A session on a ChiZhu panel and the number of writes of its opening.
fn opened(bench: &Bench) -> (Box<dyn PanelSession>, usize) {
    let session = bench.greeted();
    let sent = bench.panel.sent().len();
    (session, sent)
}

/// A file of `base` bytes and 100 for each point of quality.
fn growing(bench: &Bench, base: usize) {
    bench.encoder.sized(base);
    bench.encoder.per_point.store(100, Ordering::Relaxed);
}

#[test]
fn the_quality_goes_down_by_five_until_the_file_fits() {
    assert_eq!(MAX_JPEG_BYTES, 400_000);
    for bench in [Bench::chizhu(None), Bench::trofeo("TrofeoVision")] {
        let (mut session, _) = opened(&bench);
        assert_eq!(session.description().max_frame_bytes, Some(400_000));
        // 400,000 exactly at quality 40, well below the 50 where the C# stops.
        growing(&bench, 396_000);
        session.set_jpeg_quality(50);
        let picture = fitting(session.as_ref(), [0; 3]);
        session.send(&picture, bench.context()).unwrap();
        assert_eq!(bench.encoder.qualities(), [50, 45, 40]);
    }
}

#[test]
fn a_picture_that_never_fits_is_not_sent_and_the_next_one_is() {
    let bench = Bench::chizhu(None);
    let (mut session, sent) = opened(&bench);
    bench.encoder.sized(400_001);
    let picture = fitting(session.as_ref(), [0; 3]);
    let error = session.send(&picture, bench.context()).err().unwrap();
    assert!(
        matches!(error, PanelError::Jpeg(JpegError::TooLarge { .. })),
        "{error:?}"
    );
    assert_eq!(bench.panel.sent().len(), sent);
    bench.encoder.sized(100);
    let picture = fitting(session.as_ref(), [1; 3]);
    session.send(&picture, bench.context()).unwrap();
    assert_eq!(bench.panel.sent().len(), sent + 1);
}

#[test]
fn a_frame_prepared_ahead_is_not_encoded_again() {
    let bench = Bench::chizhu(None);
    bench.encoder.sized(10);
    let (mut session, _) = opened(&bench);
    let picture = fitting(session.as_ref(), [0; 3]);
    session.preparer().unwrap().prepare(&picture);
    session.prepare(&picture).unwrap();
    session.send(&picture, bench.context()).unwrap();
    assert_eq!(bench.encoder.qualities(), [90]);
    // Another brightness or quality is another picture.
    session.set_brightness(20, bench.context()).unwrap();
    session.send(&picture, bench.context()).unwrap();
    session.set_jpeg_quality(60);
    session.send(&picture, bench.context()).unwrap();
    assert_eq!(bench.encoder.qualities(), [90, 90, 60]);
}

#[test]
fn brightness_is_applied_to_the_picture_and_nothing_is_said_to_the_panel() {
    let bench = Bench::chizhu(None);
    bench.encoder.sized(10);
    bench.panel.push_read(&tr::chizhu_reply("SSCRM-V1", 4, 1));
    let settings = PanelSettings::with_brightness(50);
    let mut driver = bench.driver();
    let mut session = driver.open(settings, bench.context()).ok().unwrap();
    let picture = fitting(session.as_ref(), [200, 100, 50]);
    session.send(&picture, bench.context()).unwrap();
    let sent = bench.panel.sent().len();
    session.set_brightness(100, bench.context()).unwrap();
    assert_eq!(bench.panel.sent().len(), sent);
    session.send(&picture, bench.context()).unwrap();
    let pixels: Vec<_> = bench
        .encoder
        .seen
        .lock()
        .unwrap()
        .iter()
        .map(|c| c.1)
        .collect();
    assert_eq!(pixels, [[100, 50, 25], [200, 100, 50]]);
}

/// An overlay that paints the first pixel with `value`.
fn overlay(value: u8) -> Arc<Frame> {
    let data = vec![value, value, value, 255];
    let (format, alpha) = (PixelFormat::Rgba8888, AlphaType::Premultiplied);
    Arc::new(Frame::new(1, 1, format, alpha, data).unwrap())
}

/// The first pixel encoded for each rotation on a panel saved with a mask.
fn masked(sub: u8) -> Vec<u8> {
    let bench = Bench::chizhu(None);
    bench.encoder.sized(10);
    bench.panel.push_read(&tr::chizhu_reply("SSCRM-V3", 6, sub));
    let mut config = bench.config();
    config.mask = Some(MaskOverlays([10, 20, 30, 40].map(overlay)));
    let links = bench.links();
    let encoder = bench.encoder.clone();
    let driver = ip_panels::thermalright::ThermalrightDriver::new(config, links, encoder);
    let settings = PanelSettings::default();
    let mut session = driver
        .unwrap()
        .open(settings, bench.context())
        .ok()
        .unwrap();
    let turns = [
        Rotation::None,
        Rotation::Deg90,
        Rotation::Deg180,
        Rotation::Deg270,
    ];
    for rotation in turns {
        let plan = session.frame_plan(rotation);
        let picture = frame(plan.width, plan.height, [0; 3]);
        session.send(&picture, bench.context()).unwrap();
    }
    let seen = bench.encoder.seen.lock().unwrap();
    seen.iter().map(|call| call.1[0]).collect()
}

// `TDT:169-175`, `:294-341`: deduced from the C#.
#[test]
fn the_mask_of_the_rotation_is_drawn_and_the_levita_takes_the_opposite_one() {
    assert_eq!(masked(1), [10, 20, 30, 40]);
    assert_eq!(masked(3), [30, 40, 10, 20]);
}

#[test]
fn a_frame_of_another_size_or_format_is_refused() {
    let bench = Bench::chizhu(None);
    let (mut session, sent) = opened(&bench);
    let small = frame(2, 2, [0; 3]);
    let error = session.send(&small, bench.context()).err().unwrap();
    assert!(matches!(error, PanelError::Frame(_)), "{error:?}");
    let black = Frame::black(480, 480, PixelFormat::Bgra8888).unwrap();
    let refused = session.send(&black, bench.context());
    assert_eq!(refused, Err(PanelError::Format));
    assert_eq!(bench.panel.sent().len(), sent);
}

#[test]
fn the_panel_is_described_as_the_model_that_answered() {
    let bench = Bench::trofeo("TrofeoVision");
    bench.panel.push_read(&tr::trofeo_reply(0x40));
    let session = bench.open().ok().unwrap();
    let description = session.description();
    let found = model("TrofeoVision1600x720");
    assert_eq!(description.model, found.name);
    assert_eq!((description.width, description.height), (1600, 720));
    assert_eq!(description.format, PixelFormat::Rgba8888);
    assert_eq!(description.alpha, AlphaType::Opaque);
    assert_eq!(description.max_fps, 60);
}
