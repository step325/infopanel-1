//! More rows of the decision table: homonyms that cannot all be judged, sizes of
//! no family and serial numbers of the video interface alone. The nearest,
//! `ms9132_choice.rs` and `ms9132_choice_alone.rs`, are long already.
#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::PanelError::{Busy, OtherFamily, Transport};
use ip_panels::ms9132::Ms9132Kind;
use ip_transport::{DeviceInfo, TransportError};
use ms9::table::{BARE, Row, check, hid, name, row, video};

/// Two bridges, each with both interfaces.
fn pair(serials: [&str; 2], places: [&str; 2]) -> Vec<DeviceInfo> {
    let [a, b] = serials;
    let [p, q] = places;
    vec![hid(1, a, p), video(1, a, p), hid(2, b, q), video(2, b, q)]
}

fn twins(serial: &str) -> Vec<DeviceInfo> {
    pair([serial, serial], ["p1", "p2"])
}

fn single(of_hid: &str, of_video: &str) -> Vec<DeviceInfo> {
    vec![hid(1, of_hid, "p1"), video(1, of_video, "p1")]
}

#[test]
fn a_reserved_homonym_is_never_taken_instead_of_the_other() {
    let reserved = || vec![format!(r"{BARE}\usb-2")];
    let denied = Err(Transport(TransportError::AccessDenied));
    let mut broken = row("the free twin does not open", twins(""), name(""), denied);
    broken.broken = true;
    broken.reserved = reserved();
    let mut held = row("the free twin is busy", twins(""), name(""), Err(Busy));
    held.held = Some(format!(r"{BARE}\usb-1"));
    held.reserved = reserved();
    check(vec![broken, held]);
}

#[test]
fn a_homonym_in_use_is_not_passed_over() {
    let mut mute = row(
        "busy DS339, mute homonym",
        twins("SAME"),
        name("SAME"),
        Err(Busy),
    );
    mute.edids = ["ds339", "silent"];
    mute.held = Some(name("SAME"));
    let mut unsaved = row(
        "held by no saved driver",
        twins("SAME"),
        name("SAME"),
        Err(Busy),
    );
    unsaved.held = Some(format!(r"{BARE}SAME\usb-1"));
    let mut foreign = row(
        "a VMAX homonym that does not open",
        twins("SAME"),
        name("SAME"),
        Ok(2),
    );
    foreign.edids = ["vmax", "ds339"];
    foreign.broken = true;
    // accepted: no other driver saved it by its own identifier, as the C# does.
    // The busy DS339 is saved by its own interface, and the mute homonym (or one
    // of a third size) is the one bridge left.
    let both = twins("SAME");
    let mut left = row(
        "the mute homonym of a claimed one",
        both,
        name("SAME"),
        Ok(2),
    );
    left.edids = ["ds339", "silent"];
    left.held = Some(format!(r"{BARE}SAME\usb-1"));
    left.reserved = vec![format!(r"{BARE}SAME\usb-1")];
    check(vec![mute, unsaved, foreign, left]);
}

#[test]
fn a_size_of_no_family_is_driven_when_there_is_no_choice() {
    let saved = |what, kind, size, wanted| {
        let mut one = row(what, single("SER1", "SER1"), name("SER1"), wanted);
        one.kind = kind;
        one.edids = [size, "ds339"];
        one
    };
    let mut rows: Vec<Row> = Vec::new();
    for kind in [Ms9132Kind::Ds339, Ms9132Kind::Vmax46] {
        for size in ["480x1280", "960x376", "480x480", "462x1920"] {
            rows.push(saved(size, kind, size, Ok(1)));
        }
    }
    let (ds339, vmax) = (Ms9132Kind::Ds339, Ms9132Kind::Vmax46);
    rows.extend([
        saved("320x960 as a DS339", ds339, "320x960", Err(OtherFamily)),
        saved("320x240 as a VMAX", vmax, "320x240", Err(OtherFamily)),
        saved("376x960 as a VMAX", vmax, "376x960", Err(OtherFamily)),
    ]);
    check(rows);
}

#[test]
fn the_serial_number_of_the_video_interface_hides_nothing() {
    let listed = vec![
        hid(1, "", "p1"),
        video(1, "V1", "p1"),
        hid(2, "SER2", "p2"),
        video(2, "SER2", "p2"),
    ];
    let bare = row(
        "the bare name looks at the HID alone",
        listed,
        name(""),
        Ok(1),
    );
    let alone = row(
        "one bridge of two serials",
        single("H1", "V1"),
        name("GONE"),
        Ok(1),
    );
    let both = pair(["SER1", "SER2"], ["p1", "p2"]);
    let mut beside = row("the VMAX beside is not touched", both, name("SER1"), Ok(1));
    beside.edids = ["ds339", "vmax"];
    beside.untouched = Some(2);
    let one = single("SER1", "SER1");
    let wanted = Err(Busy);
    let mut own = row(
        "reserved by its own second entry",
        one,
        name("SER1"),
        wanted,
    );
    own.reserved = vec![format!(r"{BARE}SER1\usb-1")];
    check(vec![bare, alone, beside, own]);
}
