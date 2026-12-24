//! Encoding apart from the transfer, as the render and send tasks of the C#
//! (`TuringPanelUsbDeviceTask.cs:54-58,162-239`, deduced from reading): only the
//! transfer is timed, a failed picture is given up and the panel stays open.
//! The nearest, `des_images.rs`, drives a session without the lifecycle.
#![cfg(all(feature = "turing-usb", feature = "lianli"))]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod common;
mod des;

use std::sync::Arc;
use std::time::Duration;

use des::{Bench, Fault, answer, level, red};
use ip_frame::Frame;
use ip_panels::{
    FramePlan, PanelEvent, PanelFeed, PanelJob, PanelObserver, PanelSettings, SharedPreparer,
    run_panel,
};
use ip_transport::StopSignal;

/// The same picture for a number of turns.
struct Feed<'a> {
    bench: &'a Bench,
    frame: Arc<Frame>,
    turns: usize,
    /// Prepares each frame before handing it over, as a drawing thread.
    ahead: bool,
    preparer: Option<SharedPreparer>,
    /// The quality asked from the given number of turns left.
    requality: Option<(usize, u8)>,
    settings: PanelSettings,
}

impl<'a> Feed<'a> {
    fn new(bench: &'a Bench, turns: usize) -> Self {
        Self {
            bench,
            frame: red(480, 1920),
            turns,
            ahead: false,
            preparer: None,
            requality: None,
            settings: PanelSettings::default(),
        }
    }
}

impl PanelFeed for Feed<'_> {
    fn opened(&mut self, preparer: Option<SharedPreparer>) {
        self.preparer = preparer;
    }

    fn settings(&mut self) -> PanelSettings {
        if let Some((at, quality)) = self.requality
            && self.turns == at
        {
            self.settings.jpeg_quality = quality;
        }
        self.settings
    }

    fn frame(&mut self, _plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        if self.turns == 0 {
            self.bench.stop.stop();
            return Ok(None);
        }
        self.turns -= 1;
        if self.ahead {
            let preparer = self.preparer.as_ref().ok_or("no preparer")?;
            preparer.prepare(&self.frame);
        }
        Ok(Some(self.frame.clone()))
    }
}

/// Writes what happens, and stops a panel that would fail for ever.
struct Events {
    lines: Vec<String>,
    stop: StopSignal,
}

impl PanelObserver for Events {
    fn event(&mut self, event: PanelEvent<'_>) {
        let line = match event {
            PanelEvent::Sent { frame_time, .. } => format!("sent {}", frame_time.as_millis()),
            PanelEvent::Dropped(_) => "dropped".to_owned(),
            PanelEvent::Failed(error) => format!("failed {error}"),
            PanelEvent::Opened(_) => "opened".to_owned(),
            PanelEvent::Closed => "closed".to_owned(),
        };
        self.lines.push(line);
        if self.lines.len() > 12 {
            self.stop.stop();
        }
    }
}

/// Runs the lifecycle over a screen that answers everything.
fn run(bench: &Bench, mut feed: Feed<'_>) -> Vec<String> {
    for _ in 0..bench.handshake_length() + feed.turns + 2 {
        answer(&bench.panel, Some(&level(0)));
    }
    let mut driver = bench.driver();
    let mut events = Events {
        lines: Vec::new(),
        stop: bench.stop.clone(),
    };
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut events,
    };
    run_panel(job, bench.context());
    events.lines
}

// The 10 ms are the flush of the exchange; the C# times `DrawJpeg` alone.
#[test]
fn the_time_of_a_frame_is_that_of_its_transfer_not_of_its_encoding() {
    for lian_li in [false, true] {
        let bench = Bench::new(lian_li);
        bench.encoder.slow(&bench.clock, Duration::from_millis(40));
        let events = run(&bench, Feed::new(&bench, 1));
        assert_eq!(events, ["opened", "sent 10", "closed"], "{lian_li}");
    }
}

#[test]
fn a_frame_prepared_by_the_drawing_side_is_not_encoded_again() {
    let bench = Bench::new(false);
    let mut feed = Feed::new(&bench, 3);
    feed.ahead = true;
    feed.requality = Some((1, 70));
    let events = run(&bench, feed);
    assert_eq!(events.len(), 5, "{events:?}");
    // Once per quality, at the quality the panel was told before drawing.
    assert_eq!(bench.encoder.qualities(), [90, 70]);
}

// The C# skips the picture it could not encode and encodes it again at the
// next period, still profile or not (`TuringPanelUsbDeviceTask.cs:171-180`).
#[test]
fn an_encoder_that_fails_or_panics_once_is_asked_again_for_the_same_picture() {
    for fault in [Fault::Error, Fault::Panic] {
        let bench = Bench::new(false);
        bench.encoder.fail_next(fault);
        let events = run(&bench, Feed::new(&bench, 2));
        assert_eq!(events, ["opened", "dropped", "sent 10", "closed"]);
    }
}

#[test]
fn an_encoder_that_stays_broken_is_tried_every_period_and_reported_once() {
    let bench = Bench::new(false);
    bench.encoder.break_for_good();
    let events = run(&bench, Feed::new(&bench, 30));
    assert_eq!(events, ["opened", "dropped", "closed"]);
    assert_eq!(bench.encoder.calls().len(), 30);
}

#[test]
fn an_encoder_that_panics_on_a_layer_of_the_start_does_not_end_the_panel() {
    let bench = Bench::new(true);
    bench.encoder.fail_next(Fault::Panic);
    let events = run(&bench, Feed::new(&bench, 1));
    assert_eq!(events, ["opened", "sent 10", "closed"]);
}

#[test]
fn a_picture_that_does_not_fit_is_reported_once_until_it_or_the_quality_changes() {
    let bench = Bench::new(true);
    bench.encoder.resize(|_| 512_001);
    let mut feed = Feed::new(&bench, 30);
    feed.requality = Some((10, 70));
    let events = run(&bench, feed);
    assert_eq!(events, ["opened", "dropped", "dropped", "closed"]);
}
