//! Flicker Fix and the display mask changed while the panel runs, which the C#
//! reads at every picture (`TDT:170`, `:178`). The nearest,
//! `thermalright_ly_rules.rs` and `thermalright_pictures.rs`, set both before
//! the opening.
#![cfg(feature = "thermalright")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod tr;

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};
use ip_panels::thermalright::{MaskOverlays, PictureOptions};
use ip_panels::{
    FramePlan, PanelDriver, PanelEvent, PanelFeed, PanelJob, PanelObserver, PanelSession,
    PanelSettings, run_panel,
};
use ip_transport::StopSignal;
use tr::{Bench, chizhu_reply, fitting};

fn open(bench: &Bench) -> (PictureOptions, Box<dyn PanelSession>) {
    bench.encoder.sized(10);
    let mut driver = bench.driver();
    let options = driver.picture_options();
    assert_eq!(options.shown_height(), None);
    let settings = PanelSettings::default();
    let session = driver.open(settings, bench.context()).ok().unwrap();
    (options, session)
}

/// One turn of the loop: the plan, then the picture.
fn turn(bench: &Bench, session: &mut dyn PanelSession, picture: &Frame) {
    session.frame_plan(Rotation::None);
    session.send(picture, bench.context()).unwrap();
}

#[test]
fn the_flicker_fix_changes_with_the_next_picture() {
    let bench = Bench::bulk("TrofeoVision916");
    bench.panel.push_read(&[3]);
    let (options, mut session) = open(&bench);
    let picture = fitting(session.as_ref(), [0; 3]);
    let heights = || {
        let shapes = bench.encoder.shapes.lock().unwrap();
        shapes.iter().map(|shape| shape.1).collect::<Vec<_>>()
    };
    assert_eq!(options.shown_height(), Some(480));
    turn(&bench, session.as_mut(), &picture);
    options.set_flicker_fix(true);
    assert_eq!(options.shown_height(), Some(462));
    turn(&bench, session.as_mut(), &picture);
    assert_eq!(heights(), [480, 462]);
    // The frames are still rendered whole.
    assert_eq!(session.description().height, 480);
}

/// An overlay that paints the first pixel with `value`.
fn overlay(value: u8) -> Arc<Frame> {
    let data = vec![value, value, value, 255];
    let (format, alpha) = (PixelFormat::Rgba8888, AlphaType::Premultiplied);
    Arc::new(Frame::new(1, 1, format, alpha, data).unwrap())
}

#[test]
fn the_mask_changes_with_the_next_picture() {
    let bench = Bench::chizhu(None);
    bench.panel.push_read(&chizhu_reply("SSCRM-V3", 6, 1));
    let (options, mut session) = open(&bench);
    let picture = fitting(session.as_ref(), [0; 3]);
    turn(&bench, session.as_mut(), &picture);
    options.set_mask(Some(MaskOverlays([10, 20, 30, 40].map(overlay))));
    turn(&bench, session.as_mut(), &picture);
    options.set_mask(Some(MaskOverlays([50, 20, 30, 40].map(overlay))));
    turn(&bench, session.as_mut(), &picture);
    let seen = bench.encoder.seen.lock().unwrap();
    let first: Vec<u8> = seen.iter().map(|call| call.1[0]).collect();
    assert_eq!(first, [0, 10, 50]);
    // Only the 9.16" LY has rows to cut.
    options.set_flicker_fix(true);
    assert_eq!(options.shown_height(), Some(720));
}

/// What the feed changes, the file getting smaller at the third turn.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Change {
    /// The flicker fix, turned on at the third turn.
    FlickerFix,
    /// A mask, chosen at the third turn.
    Mask,
    /// A mask chosen from the start: passing it again changes nothing.
    SameMask,
}

/// One still picture, the same choices made again at every turn.
struct Toggling<'a> {
    bench: &'a Bench,
    options: PictureOptions,
    change: Change,
    /// The same pictures at every choice.
    mask: MaskOverlays,
    stop: StopSignal,
    picture: Arc<Frame>,
    turns: u32,
}

impl Toggling<'_> {
    fn choose(&self) {
        let late = self.turns >= 3;
        match self.change {
            Change::FlickerFix => self.options.set_flicker_fix(late),
            Change::Mask if !late => self.options.set_mask(None),
            Change::Mask | Change::SameMask => self.options.set_mask(Some(self.mask.clone())),
        }
    }
}

impl PanelFeed for Toggling<'_> {
    fn settings(&mut self) -> PanelSettings {
        PanelSettings::default()
    }

    fn frame(&mut self, _: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        self.turns += 1;
        if self.turns == 3 {
            self.bench.encoder.sized(100);
        }
        self.choose();
        if self.turns == 8 {
            self.stop.stop();
        }
        Ok(Some(self.picture.clone()))
    }
}

#[derive(Default)]
struct Outcomes {
    dropped: u32,
    sent: u32,
}

impl PanelObserver for Outcomes {
    fn event(&mut self, event: PanelEvent<'_>) {
        match event {
            PanelEvent::Dropped(_) => self.dropped += 1,
            PanelEvent::Sent { .. } => self.sent += 1,
            _ => {}
        }
    }
}

/// Runs the loop on a picture too big until the third turn.
fn given_up(bench: &Bench, change: Change) -> Outcomes {
    bench.panel.push_read(&[3]);
    bench.encoder.sized(240_000);
    let mut driver = bench.driver();
    let mut feed = Toggling {
        bench,
        options: driver.picture_options(),
        change,
        mask: MaskOverlays([10, 20, 30, 40].map(overlay)),
        stop: bench.stop.clone(),
        picture: tr::frame(1920, 480, [0; 3]),
        turns: 0,
    };
    if change == Change::SameMask {
        feed.options.set_mask(Some(feed.mask.clone()));
    }
    let mut told = Outcomes::default();
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut told,
    };
    run_panel(job, bench.context());
    told
}

#[test]
fn a_picture_given_up_is_tried_again_when_the_options_change() {
    for change in [Change::FlickerFix, Change::Mask, Change::SameMask] {
        let bench = Bench::bulk("TrofeoVision916");
        let told = given_up(&bench, change);
        assert_eq!(told.dropped, 1, "{change:?}");
        assert_eq!(told.sent > 0, change != Change::SameMask, "{change:?}");
        if change == Change::FlickerFix {
            let shapes = bench.encoder.shapes.lock().unwrap();
            assert_eq!(shapes.last().map(|shape| shape.1), Some(462));
        }
    }
}
