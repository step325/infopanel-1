//! UYVY and the startup of the Linux port.

#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::ExitBudget;
use ip_panels::ms9132::{Ms9132Kind, Ms9132Pixels, Ms9132Variant};
use ms9::{Bench, case, fitting, journal, without_probe};

/// The writes of one picture of the oracle of the Linux port.
fn linux_frame(size: &str) -> Vec<String> {
    let lines = include_str!("data/ms9132/linux.txt").lines();
    let start = format!("frame {size}");
    let from = lines.skip_while(|line| *line != start).skip(1);
    let writes = from.take_while(|line| line.starts_with("W "));
    writes.map(str::to_owned).collect()
}

fn uyvy() -> Ms9132Variant {
    Ms9132Variant {
        pixels: Ms9132Pixels::Uyvy,
        ..Ms9132Variant::WINDOWS
    }
}

/// Opens with the Windows startup in UYVY and sends one picture.
fn send_uyvy(kind: Ms9132Kind, brightness: u8) -> Vec<String> {
    let bench = Bench::new(kind);
    let name = match kind {
        Ms9132Kind::Ds339 => ("ds339.txt", "native"),
        Ms9132Kind::Vmax46 => ("vmax.txt", "default"),
    };
    ms9::queue(&bench.panel, &bench.edid, &case(name.0, name.1));
    let driver = bench.driver().with_variant(uyvy());
    let mut session = bench.open_with(driver, brightness).ok().unwrap();
    let frame = fitting(session.as_ref());
    session.send(&frame, bench.context()).unwrap();
    journal(&bench.panel, &bench.clock)
}

fn writes(lines: &[String]) -> Vec<String> {
    let writes = lines.iter().filter(|line| line.starts_with("W "));
    writes.cloned().collect()
}

#[test]
fn uyvy_pictures_are_those_of_the_linux_port() {
    for brightness in [100, 50] {
        let lines = send_uyvy(Ms9132Kind::Ds339, brightness);
        assert_eq!(
            writes(&lines),
            linux_frame(&format!("376x960 {brightness}"))
        );
    }
}

#[test]
fn uyvy_changes_only_the_input_format_of_the_windows_startup() {
    let format = |lines: &[String]| {
        let wanted = lines.iter().filter(|line| line.starts_with("set 00a601"));
        wanted.cloned().collect::<Vec<_>>()
    };
    let ds339 = send_uyvy(Ms9132Kind::Ds339, 100);
    assert_eq!(format(&ds339), ["set 00a601017803c02200"]);
    let vmax = send_uyvy(Ms9132Kind::Vmax46, 100);
    assert_eq!(format(&vmax), ["set 00a601014003c02200"]);
}

#[test]
fn the_linux_startup_reads_nothing_back_and_turns_the_video_on_at_once() {
    // Set only: the port reads replies to B5 alone.
    let bench = Bench::new(Ms9132Kind::Ds339);
    ms9::queue(&bench.panel, &bench.edid, &[]);
    let driver = bench.driver().with_variant(Ms9132Variant::LINUX_DS339);
    let mut session = bench.open_with(driver, 100).ok().unwrap();
    let opening = without_probe(journal(&bench.panel, &bench.clock));
    assert_eq!(opening, case("linux.txt", "mode"));

    for _ in 0..3 {
        let frame = fitting(session.as_ref());
        session.send(&frame, bench.context()).unwrap();
    }
    let lines = journal(&bench.panel, &bench.clock);
    let sent = &lines[5 * 3 + opening.len()..];
    let one = linux_frame("376x960 100");
    assert_eq!(sent, [&one[..], &one[..], &one[..]].concat());

    let context = bench.context();
    session
        .close(&ExitBudget::new(context.clock, context.exit_budget))
        .unwrap();
    let after = journal(&bench.panel, &bench.clock);
    assert_eq!(after[lines.len()..], case("linux.txt", "off"));
}

#[test]
fn the_vmax_has_no_linux_startup_of_its_own() {
    // The port drives it with the startup of Windows and UYVY.
    let bench = Bench::new(Ms9132Kind::Vmax46);
    ms9::queue(&bench.panel, &bench.edid, &case("vmax.txt", "default"));
    let driver = bench.driver().with_variant(Ms9132Variant::LINUX_DS339);
    let _session = bench.open_with(driver, 100).ok().unwrap();
    let lines = without_probe(journal(&bench.panel, &bench.clock));
    assert_eq!(lines[0], "set 00b5ff000000000000");
}
