//! Which port is taken, the compatible PIDs and the life of the panel when the
//! renderer gives nothing.

#![cfg(feature = "jpeg-serial")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod js;

use std::sync::Arc;
use std::time::Duration;

use ip_frame::Frame;
use ip_panels::jpeg_serial::{JL_OEM_PIDS, JpegSerialModel, discover, jl_command, jl_envelope};
use ip_panels::{
    FramePlan, PanelDriver, PanelError, PanelFeed, PanelJob, PanelSettings, run_panel,
};
use js::{Bench, SAVED_ID, fitting, listed, pattern, writes};

#[test]
fn the_saved_identifier_wins_over_the_saved_port() {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    bench.opener.set_device("COM9", bench.port.clone());
    bench.enumerator.set_devices(vec![
        listed("COM5", r"USB\VID_33C3&PID_7788\OTHER", 0x7788),
        listed("COM9", SAVED_ID, 0x7788),
    ]);
    let _session = bench.open();
    assert_eq!(bench.opener.openings()[0].path, "COM9");
}

#[test]
fn the_saved_port_is_taken_when_no_identifier_matches() {
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    bench.enumerator.set_devices(vec![
        listed("COM4", "a", 0x7788),
        listed("COM5", "b", 0x7788),
    ]);
    let _session = bench.open();
    assert_eq!(bench.opener.openings()[0].path, "COM5");
}

#[test]
fn a_port_of_another_device_is_not_opened() {
    // The C# opens the saved COM whatever is behind it.
    let bench = Bench::new(JpegSerialModel::Ds916);
    bench
        .enumerator
        .set_devices(vec![listed("COM5", "a", 0x7788)]);
    assert_eq!(bench.open_at(100).err(), Some(PanelError::NotFound));
}

#[test]
fn the_pids_of_other_brands_are_an_option() {
    assert_eq!(JL_OEM_PIDS, 0x7791..=0x7810);
    let bench = Bench::new(JpegSerialModel::ChillArc360);
    let other = listed("COM5", SAVED_ID, 0x7795);
    assert!(!bench.driver().recognizes(&other));
    let mut config = bench.config();
    config.oem_pids = true;
    let driver = bench.driver_with(config);
    assert!(driver.recognizes(&other));
    // The SPI variant speaks another protocol.
    assert!(!driver.recognizes(&listed("COM5", SAVED_ID, 0x7793)));
    assert!(!driver.recognizes(&listed("COM5", SAVED_ID, 0xf101)));
}

#[test]
fn the_list_names_each_port_with_its_model() {
    let bench = Bench::new(JpegSerialModel::Ds916);
    bench.enumerator.set_devices(vec![
        listed("COM1", "a", 0xf101),
        listed("COM2", "b", 0x7788),
        listed("COM3", "c", 0x7800),
        listed("COM4", "d", 0x1234),
    ]);
    let mut links = bench.links();
    let found = |links: &mut _, oem| {
        let panels = discover(links, oem).unwrap().into_iter();
        let seen: Vec<_> = panels.map(|(info, model)| (info.path, model)).collect();
        seen
    };
    let plain = [
        ("COM1".to_owned(), JpegSerialModel::Ds916),
        ("COM2".to_owned(), JpegSerialModel::ChillArc360),
    ];
    assert_eq!(found(&mut links, false), plain);
    assert_eq!(found(&mut links, true).len(), 3);
}

/// Draws one picture, then nothing for `quiet` turns of a second each.
struct Once {
    frame: Option<Arc<Frame>>,
    quiet: u32,
    stop: ip_transport::StopSignal,
}

impl PanelFeed for Once {
    fn settings(&mut self) -> PanelSettings {
        PanelSettings {
            target_fps: 2,
            ..PanelSettings::default()
        }
    }

    fn frame(&mut self, _plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        if self.quiet == 0 {
            self.stop.stop();
        }
        self.quiet = self.quiet.saturating_sub(1);
        Ok(self.frame.take())
    }
}

struct Deaf;

impl ip_panels::PanelObserver for Deaf {
    fn event(&mut self, _event: ip_panels::PanelEvent<'_>) {}
}

/// Runs a panel on a renderer that gives one picture and then nothing; returns
/// what was written after the picture, without the close.
fn starve(model: JpegSerialModel) -> Vec<Vec<u8>> {
    let bench = Bench::new(model);
    let probe = bench.open();
    let frame = fitting(probe.as_ref(), 7);
    drop(probe);
    bench.greet();
    let before = writes(&bench.port).len();
    let mut driver = bench.driver();
    let mut feed = Once {
        frame: Some(frame),
        quiet: 6,
        stop: bench.stop.clone(),
    };
    let job = PanelJob {
        driver: &mut driver,
        feed: &mut feed,
        observer: &mut Deaf,
    };
    run_panel(job, bench.context());
    writes(&bench.port).split_off(before)
}

#[test]
fn a_jl_with_nothing_to_show_gets_a_keep_alive_every_second() {
    let after = starve(JpegSerialModel::ChillArc360);
    let alive = jl_command(0x11, &[]);
    let envelope = jl_envelope(&pattern(1000)).unwrap();
    let at = after.iter().position(|write| *write == envelope).unwrap();
    // Six turns of half a second after the picture: three seconds.
    let rest = &after[at + 2..after.len() - 1];
    assert_eq!(rest, [alive.clone(), alive.clone(), alive]);
    assert_eq!(after.last(), Some(&jl_command(0x21, &[])));
}

#[test]
fn a_ds916_with_nothing_to_show_gets_its_last_picture_every_second() {
    let after = starve(JpegSerialModel::Ds916);
    let pictures = after.iter().filter(|write| **write == pattern(1000));
    assert_eq!(pictures.count(), 4);
}

#[test]
fn a_panel_is_opened_again_after_the_start_delay() {
    let policy = Bench::new(JpegSerialModel::Ds916)
        .driver()
        .lifecycle_policy();
    assert_eq!(policy.start_delay, Duration::from_millis(300));
    assert_eq!(
        policy.retry_delays.last(),
        Some(&Duration::from_millis(5000))
    );
}
