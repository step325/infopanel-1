//! The commands that show something and end.

#![allow(clippy::unwrap_used)]

mod common;

use std::fs;

use common::{Scratch, copy_tree, demo_folder, files, folders, logged};
use ip_app::app::{Wiring, run_cli};
use ip_app::tools::{dump_sensors, list_devices, render_once};
use ip_render::Pixels;

fn wiring(scratch: &Scratch, demo_sensors: bool) -> Wiring {
    Wiring {
        folders: folders(scratch),
        demo_sensors,
        hardware: std::sync::Arc::new(common::Bench::default()),
        plugins: std::sync::Arc::new(ip_app::SystemPlugins),
        shell: std::sync::Arc::new(common::NoShell),
        startup: None,
        owns_process: false,
    }
}

fn text(out: Vec<u8>) -> String {
    String::from_utf8(out).unwrap()
}

/// Blue, green, red and alpha of one pixel.
fn pixel(picture: &Pixels, x: usize, y: usize) -> [u8; 4] {
    let at = (y * picture.width() as usize + x) * 4;
    picture.data()[at..at + 4].try_into().unwrap()
}

/// The picture of the demo profile, and what was said.
fn demo(scratch: &Scratch, demo_sensors: bool) -> (Pixels, String) {
    let png = scratch.path().join("out.png");
    let mut out = Vec::new();
    render_once(&wiring(scratch, demo_sensors), "Demo", &png, &mut out).unwrap();
    let picture = Pixels::from_png(&fs::read(png).unwrap()).unwrap();
    (picture, text(out))
}

#[test]
fn the_demo_profile_is_drawn_with_its_svg() {
    let scratch = Scratch::new();
    copy_tree(&demo_folder(), &scratch.path().join("data"));
    let (picture, said) = demo(&scratch, true);
    assert_eq!((picture.width(), picture.height()), (640, 360));
    // The magenta of the style sheet and the white disc, at the place of the element.
    assert_eq!(pixel(&picture, 580, 64), [255, 0, 255, 255], "{said}");
    assert_eq!(pixel(&picture, 600, 84), [255, 255, 255, 255], "{said}");
    // The one picture the profile names and does not have.
    assert!(said.contains("absent.png"), "{said}");
    assert!(!said.contains("badge.svg"), "{said}");
    assert!(!said.contains("element left out"), "{said}");
}

/// The log is what a user sends to get help. The nearest test is the one above, which
/// draws the demo as it is; this one needs an element of its own.
#[test]
fn the_secrets_of_an_address_are_neither_printed_nor_logged() {
    let scratch = Scratch::new();
    let data = scratch.path().join("data");
    copy_tree(&demo_folder(), &data);
    let items = data.join("profiles").join(format!("{}.xml", common::DEMO));
    // Nobody listens on port 1.
    let camera = "<DisplayItem xsi:type=\"ImageDisplayItem\"><Name>camera</Name>\
        <Type>URL</Type><HttpUrl>http://admin:hunter2@127.0.0.1:1/photo.png?token=s3cret\
        </HttpUrl></DisplayItem></ArrayOfDisplayItem>";
    let written = fs::read_to_string(&items).unwrap();
    fs::write(&items, written.replace("</ArrayOfDisplayItem>", camera)).unwrap();
    let (_, said) = demo(&scratch, true);
    let log = logged(&wiring(&scratch, true).folders.logs);
    for text in [said, log] {
        assert!(text.contains("127.0.0.1:1/photo.png?***"), "{text}");
        assert!(
            !text.contains("hunter2") && !text.contains("s3cret"),
            "{text}"
        );
    }
}

#[test]
fn the_sensors_reach_the_picture_and_the_profile_is_left_as_it_was() {
    let scratch = Scratch::new();
    let data = scratch.path().join("data");
    copy_tree(&demo_folder(), &data);
    let before = files(&data.join("profiles"));
    let list = fs::read(data.join("profiles.xml")).unwrap();
    let (with, _) = demo(&scratch, true);
    let (without, _) = demo(&scratch, false);
    assert_ne!(with.data(), without.data());
    assert_eq!(files(&data.join("profiles")), before);
    assert_eq!(fs::read(data.join("profiles.xml")).unwrap(), list);
    assert!(!data.join("settings.xml").exists());
}

#[test]
fn a_profile_that_is_not_there_is_named_with_those_that_are() {
    let scratch = Scratch::new();
    copy_tree(&demo_folder(), &scratch.path().join("data"));
    let png = scratch.path().join("out.png");
    let wiring = wiring(&scratch, false);
    let error = render_once(&wiring, "Nope", &png, &mut Vec::new()).unwrap_err();
    let said = error.to_string();
    assert!(said.contains("Nope") && said.contains("Demo"), "{said}");
    assert!(!png.exists());
    assert!(logged(&wiring.folders.logs).contains("Nope"));
}

/// Without the claim of the data folder a command moves and restores nothing, so it
/// cannot disturb the program that runs.
#[test]
fn a_command_leaves_damaged_files_where_they_are() {
    let scratch = Scratch::new();
    let data = scratch.path().join("data");
    copy_tree(&demo_folder(), &data);
    fs::copy(data.join("profiles.xml"), data.join("profiles.xml.bak")).unwrap();
    for name in ["settings.xml", "profiles.xml"] {
        fs::write(data.join(name), b"<broken").unwrap();
    }
    let items = data.join("profiles").join(format!("{}.xml", common::DEMO));
    fs::write(items, b"<broken").unwrap();
    let logs = data.join("logs");
    let but_log = || {
        let mut found = files(&data);
        found.retain(|(path, _)| !path.starts_with(&logs));
        found
    };
    let before = but_log();
    dump_sensors(&wiring(&scratch, true), &mut Vec::new()).unwrap();
    let (_, said) = demo(&scratch, true);
    assert!(said.contains("Demo"), "from the backup: {said}");
    assert_eq!(but_log(), before);
}

/// The demo memory of `ip-sensors`, an invented PC.
#[test]
fn the_sensors_are_listed_with_their_values() {
    let scratch = Scratch::new();
    let mut out = Vec::new();
    dump_sensors(&wiring(&scratch, true), &mut out).unwrap();
    let said = text(out);
    for wanted in ["HWiNFO -1/7/0/1", "CPU", "45", "GPU Power", "27.4 W"] {
        assert!(said.contains(wanted), "{wanted}: {said}");
    }
}

#[test]
fn without_sources_the_list_says_why_it_is_empty() {
    let scratch = Scratch::new();
    let data = scratch.path().join("data");
    fs::create_dir_all(&data).unwrap();
    let mut out = Vec::new();
    dump_sensors(&wiring(&scratch, false), &mut out).unwrap();
    let said = text(out);
    assert!(said.contains("no sensor was read"), "{said}");
    assert!(
        said.contains("HWiNFO") && said.contains("LibreHardwareMonitor"),
        "{said}"
    );
}

/// What is found depends on the machine: every kind is at least reported.
#[test]
fn the_devices_of_every_kind_are_listed() {
    let mut out = Vec::new();
    list_devices(&mut out).unwrap();
    let said = text(out);
    for kind in ["USB bulk", "HID", "Serial", "SCSI"] {
        assert!(said.contains(kind), "{said}");
    }
}

fn command(line: &[&str]) -> (u8, String, String) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let arguments = line.iter().map(Into::into);
    let code = run_cli(arguments, &mut out, &mut err);
    (code, text(out), text(err))
}

#[test]
fn version_help_and_a_wrong_line_answer_without_touching_anything() {
    let version = format!("infopanel-rs {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(command(&["--version"]), (0, version, String::new()));
    let (code, out, _) = command(&["--help"]);
    assert!(code == 0 && out.contains("--render-once"), "{out}");
    let (code, out, err) = command(&["--nope"]);
    assert!(code == 2 && out.is_empty(), "{out}");
    assert!(err.contains("--nope") && err.contains("--help"), "{err}");
}
