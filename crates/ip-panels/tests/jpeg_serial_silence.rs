//! What a serial JPEG panel hears when the renderer gives nothing it can take:
//! black with no profile, and a sign of life every second while its pictures
//! are dropped. The nearest, `jpeg_serial_sessions.rs`, sends every picture.
#![cfg(feature = "jpeg-serial")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod blank;
mod js;
#[allow(dead_code, reason = "a part of the slow port of the serial tests")]
#[path = "serial_bench/slow.rs"]
mod slow;

use std::sync::Arc;
use std::time::Duration;

use ip_frame::Frame;
use ip_panels::jpeg_serial::{JpegSerialDriver, JpegSerialModel, jl_command, jl_envelope};
use ip_panels::{
    FramePlan, PanelEvent, PanelFeed, PanelJob, PanelObserver, PanelSettings, run_panel,
};
use ip_transport::StopSignal;
use js::{Bench, FakeEncoder, fitting, pattern, writes};

const MODELS: [JpegSerialModel; 2] = [JpegSerialModel::Ds916, JpegSerialModel::ChillArc360];
const SECOND: Duration = Duration::from_secs(1);

/// The bytes that carry a picture of 1000 bytes.
fn carried(model: JpegSerialModel) -> Vec<u8> {
    match model {
        JpegSerialModel::Ds916 => pattern(1000),
        _ => jl_envelope(&pattern(1000)).unwrap(),
    }
}

// `JonsboPanelDeviceTask.cs:259` and `JlPanelDeviceTask.cs:260`.
#[test]
fn with_no_profile_a_black_picture_leaves_at_every_period() {
    for model in MODELS {
        let bench = Bench::new(model);
        bench.greet();
        blank::run_without_profile(&mut bench.driver(), bench.context(), 3);
        let sent = writes(&bench.port);
        let pictures = sent.iter().filter(|write| **write == carried(model));
        assert_eq!(pictures.count(), 3, "{model:?}");
        let (width, height) = model.size();
        let shapes = bench.encoder.shapes.lock().unwrap();
        assert_eq!(*shapes, [(width, height, [0; 3])], "{model:?}");
    }
}

/// One picture, then at every turn one that never fits, at 1 FPS.
struct Choking {
    pictures: [Arc<Frame>; 2],
    encoder: Arc<FakeEncoder>,
    turn: usize,
    turns: usize,
    stop: StopSignal,
}

impl PanelFeed for Choking {
    fn settings(&mut self) -> PanelSettings {
        PanelSettings {
            target_fps: 1,
            ..PanelSettings::default()
        }
    }

    fn frame(&mut self, _plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        self.turn += 1;
        if self.turn == self.turns {
            self.stop.stop();
        }
        if self.turn == 1 {
            return Ok(Some(self.pictures[0].clone()));
        }
        self.encoder.sized(300_000);
        Ok(Some(self.pictures[1].clone()))
    }
}

struct Deaf;

impl PanelObserver for Deaf {
    fn event(&mut self, _event: PanelEvent<'_>) {}
}

/// Six turns on a port of 100,000 bytes a second; returns the writes from the
/// picture on, without the close.
fn choke(model: JpegSerialModel) -> Vec<(Duration, Duration, Vec<u8>)> {
    let bench = Bench::new(model);
    let probe = bench.open();
    let pictures = [7, 8].map(|grey| fitting(probe.as_ref(), grey));
    drop(probe);
    bench.greet();
    let mut links = bench.links();
    let speed = slow::Speed::writes_at(100_000);
    let opener = slow::SlowOpener::new(bench.opener.clone(), bench.clock.clone(), speed);
    let log = opener.log();
    links.opener = Box::new(opener);
    let mut driver = JpegSerialDriver::new(bench.config(), links, bench.encoder.clone());
    let mut feed = Choking {
        pictures,
        encoder: bench.encoder.clone(),
        turn: 0,
        turns: 6,
        stop: bench.stop.clone(),
    };
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut Deaf,
    };
    run_panel(job, bench.context());
    let mut log = log.lock().unwrap().clone();
    let at = log.iter().position(|write| write.2 == carried(model));
    log.drain(..at.unwrap());
    if model != JpegSerialModel::Ds916 {
        assert_eq!(log.pop().unwrap().2, jl_command(0x21, &[]));
    }
    log
}

// `WaitOne(1000)` in both C# send loops; the JL firmware wants a sign at least
// every 1500 ms (`JlSerialDevice.cs:22`).
#[test]
fn a_panel_left_without_pictures_is_spoken_to_after_one_second() {
    for model in MODELS {
        let log = choke(model);
        let expected = match model {
            JpegSerialModel::Ds916 => pattern(1000),
            _ => jl_command(0x11, &[]),
        };
        let silences = log
            .windows(2)
            .map(|pair| (pair[1].0 - pair[0].1, &pair[1].2));
        let signs: Vec<_> = silences.filter(|(quiet, _)| !quiet.is_zero()).collect();
        assert!(signs.len() >= 4, "{model:?}: {}", signs.len());
        for (quiet, data) in signs {
            assert_eq!(quiet, SECOND, "{model:?}");
            assert_eq!(*data, expected, "{model:?}");
        }
    }
}
