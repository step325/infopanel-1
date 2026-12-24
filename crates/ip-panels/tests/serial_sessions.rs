//! Whole sessions against those of `TuringPanelSerialTask.cs`, run unchanged by
//! `tools/oracle/turing-serial` with the DLL of the Windows program on a
//! recording port: bytes, deadlines and the order of reads are observed. The
//! port is closed after a failed greeting here; the C# leaves it open.
#![cfg(feature = "turing-serial")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod serial_bench;

use std::sync::Arc;

use ip_frame::Frame;
use ip_panels::{
    FramePlan, LifecyclePolicy, PanelDriver, PanelError, PanelEvent, PanelFeed, PanelJob,
    PanelObserver, PanelSettings, run_panel,
};
use ip_transport::{FakeDevice, SerialSettings, StopSignal};
use serial_bench::{Bench, Scenario, Turn, journal, picture};

/// Plays the turns of a scenario and marks where each begins in the journal.
struct OracleFeed {
    port: FakeDevice,
    stop: StopSignal,
    turns: std::vec::IntoIter<(Turn, String)>,
    settings: PanelSettings,
    marks: Vec<(usize, String)>,
    last: Option<(String, Arc<Frame>)>,
}

impl PanelFeed for OracleFeed {
    fn settings(&mut self) -> PanelSettings {
        self.settings
    }

    fn frame(&mut self, _plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        let Some((turn, text)) = self.turns.next() else {
            self.stop.stop();
            return Ok(None);
        };
        self.marks.push((self.port.records().len(), text));
        match turn {
            Turn::Show(spec) => {
                // The same content is the same frame, as from a real renderer.
                let frame = match &self.last {
                    Some((known, frame)) if *known == spec => frame.clone(),
                    _ => picture(&spec),
                };
                self.last = Some((spec, frame.clone()));
                Ok(Some(frame))
            }
            Turn::Light(level) => {
                self.settings.brightness = level;
                Ok(None)
            }
            Turn::Idle => Ok(None),
        }
    }
}

struct Silent;

impl PanelObserver for Silent {
    fn event(&mut self, event: PanelEvent<'_>) {
        assert!(!matches!(event, PanelEvent::Failed(_)), "{event:?}");
    }
}

fn settings_of(opening: &str) -> SerialSettings {
    let settings = SerialSettings::new(115_200);
    match opening.contains("dtr=True rts=True") {
        true => settings.with_dtr_rts(),
        false => settings,
    }
}

/// Revision A writes its pictures in pieces here and in one go in the C#: only
/// the bytes are compared.
fn bytes_only(lines: Vec<String>) -> Vec<String> {
    let strip = |line: String| {
        let words: Vec<&str> = line.split(' ').collect();
        match words[0] {
            "W" => [words[0], words[1], words[3], words[6], words[7]].join(" "),
            _ => line,
        }
    };
    lines.into_iter().map(strip).collect()
}

fn session_matches(name: &str) {
    let scenario = Scenario::load(name);
    let bench = Bench::new(scenario.model);
    scenario.queue(&bench.port);
    let mut driver = bench.driver();
    let mut feed = OracleFeed {
        port: bench.port.clone(),
        stop: bench.stop.clone(),
        turns: scenario.turns.into_iter(),
        settings: PanelSettings {
            brightness: scenario.light,
            ..PanelSettings::default()
        },
        marks: Vec::new(),
        last: None,
    };
    let job = PanelJob {
        driver: &mut driver as &mut dyn PanelDriver,
        feed: &mut feed,
        observer: &mut Silent,
    };
    run_panel(job, &LifecyclePolicy::default(), bench.context());
    let mut observed = journal(&bench.port, &feed.marks);
    let mut expected = scenario.expected;
    if name == "a" {
        (observed, expected) = (bytes_only(observed), bytes_only(expected));
    }
    assert_eq!(observed.len(), expected.len(), "{observed:#?}");
    for (at, (ours, theirs)) in observed.iter().zip(&expected).enumerate() {
        assert_eq!(ours, theirs, "line {at} of {name}");
    }
    let opening = bench.opener.openings()[0].settings;
    assert_eq!(opening, Some(settings_of(&scenario.opening)));
}

#[test]
fn a_revision_a_session_sends_the_bytes_of_the_library() {
    session_matches("a");
}

#[test]
fn a_revision_c_session_is_that_of_the_library() {
    session_matches("c");
}

#[test]
fn a_revision_e_session_is_that_of_the_library() {
    session_matches("e");
}

#[test]
fn the_round_panel_is_fed_in_tiles_as_on_windows() {
    session_matches("e21");
}

fn greeting_matches(name: &str) {
    let scenario = Scenario::load(name);
    let bench = Bench::new(scenario.model);
    scenario.queue(&bench.port);
    let opened = bench.driver().open(
        PanelSettings::with_brightness(scenario.light),
        bench.context(),
    );
    match opened {
        Ok(session) => {
            assert!(!scenario.failed, "{name} opened");
            session.close(&bench.context().farewell()).ok().unwrap();
        }
        Err(error) => {
            assert!(scenario.failed, "{name}: {error}");
            assert!(matches!(error, PanelError::Handshake(_)), "{error}");
        }
    }
    let mut expected = scenario.expected;
    if scenario.failed {
        expected.push("C close".to_owned());
    }
    assert_eq!(journal(&bench.port, &[]), expected, "{name}");
}

#[test]
fn the_greeting_is_accepted_and_refused_as_by_the_library() {
    for name in [
        "c-other",
        "c-silent",
        "c-unended",
        "e-other",
        "e-short",
        "e-21",
    ] {
        greeting_matches(name);
    }
}
