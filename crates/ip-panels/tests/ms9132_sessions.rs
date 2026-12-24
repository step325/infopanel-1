//! Whole sessions against the journal of the original C# tasks.

#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod blank;
mod ms9;

use ip_panels::ms9132::Ms9132Kind;
use ip_panels::{ExitBudget, PanelSession, RepeatPolicy};
use ip_transport::{FakeDevice, TransportKind};
use ms9::{Bench, case, fitting, journal, queue, queue_as, without_probe};

/// Opens with the replies of one case, sends `frames` pictures and closes.
fn run(bench: &Bench, file: &str, name: &str, brightness: u8, frames: usize) -> Vec<String> {
    queue(&bench.panel, &bench.edid, &case(file, name));
    play(bench, name, brightness, frames)
}

/// The session on the replies already queued.
fn play(bench: &Bench, name: &str, brightness: u8, frames: usize) -> Vec<String> {
    let driver = bench.driver();
    driver.screen_switch().set(name != "half-off");
    let mut session = bench.open_with(driver, brightness).ok().unwrap();
    for _ in 0..frames {
        let frame = fitting(session.as_ref());
        session.send(&frame, bench.context()).unwrap();
    }
    close(bench, session);
    assert_eq!(bench.panel.remaining_replies(), 0);
    without_probe(journal(&bench.panel, &bench.clock))
}

fn close(bench: &Bench, session: Box<dyn PanelSession>) {
    let context = bench.context();
    session
        .close(&ExitBudget::new(context.clock, context.exit_budget))
        .unwrap();
}

#[test]
fn the_ds339_replays_the_capture_with_video_on_after_two_pictures() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    assert_eq!(
        run(&bench, "ds339.txt", "native", 100, 3),
        case("ds339.txt", "native")
    );
}

#[test]
fn the_ds339_dims_by_truncating_a_float() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    assert_eq!(
        run(&bench, "ds339.txt", "dimmed", 50, 1),
        case("ds339.txt", "dimmed")
    );
}

#[test]
fn the_edid_chooses_the_mode_of_the_ds339_driver() {
    let mut bench = Bench::new(Ms9132Kind::Ds339);
    bench.edid = ms9::edid("zeros");
    let lines = run(&bench, "ds339.txt", "no-edid", 100, 1);
    assert_eq!(lines, case("ds339.txt", "no-edid"));

    // The choice of the bridge refuses one whose probe reads a VMAX EDID, by
    // our decision (`PIANO.md`): the sequence of the C# is reached only when
    // the probe reads nothing and the startup then reads that EDID.
    let bench = Bench::new(Ms9132Kind::Ds339);
    let (probed, block) = (ms9::edid("zeros"), ms9::edid("vmax"));
    let replies = case("ds339.txt", "vmax-edid");
    queue_as(&bench.panel, &probed, &block, &replies);
    assert_eq!(play(&bench, "vmax-edid", 100, 1), replies);
}

#[test]
fn the_vmax_turns_the_screen_on_after_the_first_picture() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    assert_eq!(
        run(&bench, "vmax.txt", "default", 99, 3),
        case("vmax.txt", "default")
    );
}

#[test]
fn the_vmax_never_reaches_full_brightness() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    assert_eq!(
        run(&bench, "vmax.txt", "full", 100, 1),
        case("vmax.txt", "full")
    );
}

#[test]
fn the_vmax_screen_switched_off_is_said_after_the_first_picture() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    assert_eq!(
        run(&bench, "vmax.txt", "half-off", 50, 2),
        case("vmax.txt", "half-off")
    );
}

#[test]
fn the_video_interface_is_opened_before_anything_is_sent() {
    let bench = Bench::new(Ms9132Kind::Ds339);
    let _session = bench.open(100);
    let openings = bench.opener.openings();
    let seen: Vec<_> = openings.iter().map(|o| (o.kind, o.interface)).collect();
    let wanted = [(TransportKind::Bulk, Some(3)), (TransportKind::Hid, None)];
    assert_eq!(seen, wanted);
}

#[test]
fn each_panel_says_what_the_renderer_has_to_give() {
    let ds339 = Bench::new(Ms9132Kind::Ds339).open(100);
    let vmax = Bench::new(Ms9132Kind::Vmax46).open(100);
    for (session, size, fps) in [(&ds339, (376, 960), 60), (&vmax, (320, 960), 30)] {
        let description = session.description();
        assert_eq!((description.width, description.height), size);
        assert_eq!(description.repeat, RepeatPolicy::Resend);
        assert_eq!(description.max_fps, fps);
    }
}

#[test]
fn closing_drops_both_channels() {
    let bench = Bench::new(Ms9132Kind::Vmax46);
    let session = bench.open(100);
    close(&bench, session);
    let closed = |panel: &FakeDevice| {
        let operations = panel.operations().into_iter();
        operations
            .filter(|op| matches!(op, ip_transport::Operation::Closed(_)))
            .count()
    };
    assert_eq!(closed(&bench.panel), 2);
}

// `JonsboPanelDeviceTask.cs:424-428` and `VmaxPanelDeviceTask.cs:193`: black
// pixels while there is no profile, without which the output of the DS339 is
// never turned on.
#[test]
fn with_no_profile_black_pictures_leave_and_the_output_is_turned_on() {
    for (kind, file, name) in [
        (Ms9132Kind::Ds339, "ds339.txt", "native"),
        (Ms9132Kind::Vmax46, "vmax.txt", "default"),
    ] {
        let bench = Bench::new(kind);
        queue(&bench.panel, &bench.edid, &case(file, name));
        blank::run_without_profile(&mut bench.driver(), bench.context(), 3);
        let sent = bench.panel.sent();
        let pictures: Vec<_> = sent.iter().filter(|data| data[0] == 0xff).collect();
        assert_eq!(pictures.len(), 3, "{kind:?}");
        for picture in pictures {
            let pixels = &picture[8..picture.len() - 8];
            assert!(pixels.iter().all(|&byte| byte == 0), "{kind:?}");
        }
        let turned_on = sent.iter().any(|data| data[..3] == [0xa6, 0x05, 0x01]);
        assert!(turned_on, "{kind:?}");
    }
}
