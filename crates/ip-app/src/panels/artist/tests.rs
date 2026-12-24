//! The pictures made for a panel.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};
use ip_model::{DisplayMask, Guid};
use ip_panels::{FramePlan, PanelFeed, PanelSettings};
use ip_render::SharedFrames;

use super::{draw, made};
use crate::panels::feed::{Desk, Feed};
use crate::panels::wanted::Live;

const PROFILE: Guid = Guid::from_bytes([3; 16]);

/// 03-66: the frame of the profile takes the size, turn and pixels of the panel;
/// those of a BeadaPanel are rounded to RGB565 as Skia does.
#[test]
fn the_picture_is_what_the_panel_takes() {
    // Two pixels side by side, BGRA: a dark blue and a red.
    let data = vec![7, 0, 0, 255, 0, 0, 255, 255];
    let format = PixelFormat::Bgra8888;
    let frame = Frame::new(2, 1, format, AlphaType::Premultiplied, data).unwrap();
    let plan = |format, rotation, size: (u32, u32)| FramePlan {
        width: size.0,
        height: size.1,
        format,
        alpha: AlphaType::Opaque,
        rotation,
    };
    let beada = plan(PixelFormat::Rgb565Le, Rotation::None, (2, 1));
    let picture = made(&frame, &beada).unwrap();
    // 7 of 255 is 0.85 of 31: rounded up to 1, where truncation gives 0.
    assert_eq!(picture.data(), [0x01, 0x00, 0x00, 0xF8]);
    let turned = plan(PixelFormat::Rgba8888, Rotation::Deg90, (1, 2));
    let picture = made(&frame, &turned).unwrap();
    assert_eq!((picture.width(), picture.height()), (1, 2));
    assert_eq!(picture.format(), PixelFormat::Rgba8888);
    assert_eq!(picture.data(), [0, 0, 7, 255, 255, 0, 0, 255]);
}

/// Every opening of a panel is given the picture, though its profile has not
/// changed since the last one (`renderTask` of the C# draws anew each time).
#[test]
fn a_panel_opened_again_is_given_the_picture_of_a_still_profile() {
    let frames = SharedFrames::new();
    let _window = frames.subscribe(PROFILE, 1);
    let (format, alpha) = (PixelFormat::Bgra8888, AlphaType::Premultiplied);
    let still = Frame::new(1, 1, format, alpha, vec![9, 9, 9, 255]).unwrap();
    frames.publish(PROFILE, still);
    let desk = Arc::new(Desk::new(Live {
        profile: Some(PROFILE),
        settings: PanelSettings::default(),
        mask: DisplayMask::None,
        flicker_fix: false,
        screen_on: true,
    }));
    let plan = FramePlan {
        width: 1,
        height: 1,
        format: PixelFormat::Rgba8888,
        alpha: AlphaType::Opaque,
        rotation: Rotation::None,
    };
    let done = AtomicBool::new(false);
    let given: Vec<bool> = thread::scope(|scope| {
        scope.spawn(|| draw(&desk, &frames, &done));
        let mut feed = Feed(desk.clone());
        // No panic before `done`: the scope would wait for the artist for ever.
        let given = (0..3)
            .map(|_| {
                feed.opened(None);
                matches!(feed.frame(&plan), Ok(Some(_)))
            })
            .collect();
        done.store(true, Ordering::Relaxed);
        given
    });
    assert_eq!(given, [true; 3]);
}

/// A panel given another profile does not wait for the period of the one before: at
/// one picture a second it would be sent black meanwhile. Nearest:
/// `a_panel_opened_again_is_given_the_picture_of_a_still_profile`, at a rate where
/// each opening is served within that second.
#[test]
fn the_first_picture_of_another_profile_does_not_wait_for_the_period_of_the_last() {
    const OTHER: Guid = Guid::from_bytes([4; 16]);
    let frames = SharedFrames::new();
    let _windows = [frames.subscribe(PROFILE, 1), frames.subscribe(OTHER, 1)];
    let (format, alpha) = (PixelFormat::Bgra8888, AlphaType::Premultiplied);
    for (profile, grey) in [(PROFILE, 9), (OTHER, 7)] {
        let still = Frame::new(1, 1, format, alpha, vec![grey, grey, grey, 255]).unwrap();
        frames.publish(profile, still);
    }
    let live = |profile| Live {
        profile: Some(profile),
        settings: PanelSettings {
            target_fps: 1,
            ..PanelSettings::default()
        },
        mask: DisplayMask::None,
        flicker_fix: false,
        screen_on: true,
    };
    let desk = Arc::new(Desk::new(live(PROFILE)));
    let plan = FramePlan {
        width: 1,
        height: 1,
        format: PixelFormat::Rgba8888,
        alpha: AlphaType::Opaque,
        rotation: Rotation::None,
    };
    let done = AtomicBool::new(false);
    let given = thread::scope(|scope| {
        scope.spawn(|| draw(&desk, &frames, &done));
        let mut feed = Feed(desk.clone());
        let mut grey = || {
            let taken = feed.frame(&plan).ok().flatten();
            taken.map(|picture| picture.data()[0])
        };
        let first = grey();
        desk.set_live(live(OTHER));
        let second = grey();
        done.store(true, Ordering::Relaxed);
        [first, second]
    });
    assert_eq!(given, [Some(9), Some(7)]);
}
