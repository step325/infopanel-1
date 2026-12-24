//! Recognition, description and refusals of the drivers. Deduced from the two
//! C# tasks; the bytes are compared in `des_sessions.rs`.
#![cfg(all(feature = "turing-usb", feature = "lianli"))]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod common;
mod des;

use std::time::Duration;

use des::{Bench, SAVED_ID, commands, red};
use ip_frame::{AlphaType, Frame, FrameError, PixelFormat, Rotation};
use ip_panels::{LifecyclePolicy, PanelDriver, PanelError, PanelSettings, RepeatPolicy, lianli};
use ip_transport::{TransportKind, UsbId};

#[test]
fn the_description_tells_what_the_renderer_must_produce() {
    for (lian_li, limit) in [(false, None), (true, Some(512_000))] {
        let bench = Bench::new(lian_li);
        let session = bench.open().ok().unwrap();
        let description = session.description();
        assert_eq!(description.model, bench.model.name);
        assert_eq!(description.repeat, RepeatPolicy::Resend);
        assert_eq!(description.max_fps, 60);
        assert_eq!(description.max_frame_bytes, limit);
        // The period is at least the mean send time, not 90% of it.
        assert_eq!(description.cadence.send_time_percent, 100);
        let plan = session.frame_plan(Rotation::Deg270);
        assert_eq!((plan.width, plan.height), (480, 1920));
        assert_eq!(plan.format, PixelFormat::Bgra8888);
        assert_eq!(plan.alpha, AlphaType::Premultiplied);
        assert_eq!(plan.rotation, Rotation::Deg270);
    }
}

#[test]
fn a_driver_recognizes_only_its_model() {
    let bench = Bench::new(true);
    let driver = bench.driver();
    assert_eq!(driver.lifecycle_policy(), LifecyclePolicy::supervised());
    let mut info = ip_transport::DeviceInfo::new(TransportKind::Bulk, "id", "p");
    info.usb_id = Some(UsbId::new(0x1cbe, 0xa088));
    assert!(driver.recognizes(&info));
    info.usb_id = Some(UsbId::new(0x1cbe, 0x0088));
    assert!(!driver.recognizes(&info));
    info.usb_id = None;
    assert!(!driver.recognizes(&info));
    assert_eq!(lianli::MODELS[0].usb_id().product, 0xa088);
}

// `IsMatching`: the saved identifier, ignoring case.
#[test]
fn the_saved_screen_is_found_by_its_identifier() {
    let bench = Bench::new(false);
    let mut other = bench.driver_of(r"USB\VID_1CBE&PID_0088\OTHER");
    let missing = other.open(PanelSettings::default(), bench.context()).err();
    assert_eq!(missing, Some(PanelError::NotFound));
    assert!(bench.opener.openings().is_empty());
    let mut lower = bench.driver_of(&SAVED_ID.to_lowercase());
    // Nothing is queued: it is found and opened, then fails to answer.
    assert!(
        lower
            .open(PanelSettings::default(), bench.context())
            .is_err()
    );
    let openings = bench.opener.openings();
    assert_eq!(openings.len(), 1);
    assert_eq!(openings[0].interface, Some(0));
}

#[test]
fn a_frame_of_another_size_or_format_is_not_sent() {
    let bench = Bench::new(true);
    let mut session = bench.open().ok().unwrap();
    let before = commands(&bench.panel).len();
    let refused = session.send(&red(480, 1919), bench.context());
    assert!(matches!(
        refused,
        Err(PanelError::Frame(FrameError::Size { .. }))
    ));
    let opaque = Frame::black(480, 1920, PixelFormat::Bgra8888).unwrap();
    let refused = session.send(&opaque, bench.context());
    assert_eq!(refused, Err(PanelError::Format));
    assert_eq!(commands(&bench.panel).len(), before);
    assert!(bench.encoder.calls().len() == 1, "only the black layer");
}

#[test]
fn a_brightness_is_followed_by_a_sync_and_a_pause() {
    let bench = Bench::new(false);
    let mut session = bench.open().ok().unwrap();
    for _ in 0..2 {
        des::answer(&bench.panel, Some(&des::level(0)));
    }
    let before = bench.clock.sleeps().len();
    session.set_brightness(200, bench.context()).unwrap();
    let sent = commands(&bench.panel);
    let tail: Vec<_> = sent[sent.len() - 2..]
        .iter()
        .map(|c| (c[0], c[8]))
        .collect();
    assert_eq!(tail, [(14, 100), (10, 0)]);
    assert_eq!(bench.clock.sleeps()[before..], [Duration::from_millis(200)]);
    assert!(session.set_brightness(10, bench.context()).is_err());
}

// Deduced: `TargetFrameRate` is cast to a byte unchecked in the C#, and kept
// within 1-60 by the Linux port.
// `TargetFrameRate` is read at every start of the work
// (`LianLiPanelDeviceTask.cs:115`), deduced from reading.
#[test]
fn a_lian_li_opened_again_is_told_the_frame_rate_of_the_moment() {
    let bench = Bench::new(true);
    let mut driver = bench.driver();
    for target_fps in [20, 45] {
        for _ in 0..10 {
            des::answer(&bench.panel, Some(&des::level(0)));
        }
        let settings = PanelSettings {
            target_fps,
            ..PanelSettings::default()
        };
        driver.open(settings, bench.context()).unwrap();
    }
    let sent = commands(&bench.panel);
    let rates = sent.iter().filter(|command| command[0] == 15);
    let told: Vec<u8> = rates.map(|command| command[8]).collect();
    assert_eq!(told, [20, 45]);
}

#[test]
fn the_frame_rate_told_to_a_lian_li_stays_within_1_and_60() {
    for (saved, told) in [(0, 1), (30, 30), (300, 60)] {
        let bench = Bench::new(true);
        for _ in 0..10 {
            des::answer(&bench.panel, Some(&des::level(0)));
        }
        let settings = PanelSettings {
            target_fps: saved,
            ..PanelSettings::default()
        };
        bench.driver().open(settings, bench.context()).unwrap();
        let sent = commands(&bench.panel);
        let rate = sent.iter().find(|command| command[0] == 15).unwrap();
        assert_eq!(rate[8], told);
    }
}
