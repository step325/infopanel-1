//! Which bridge a driver opens, as a decision table (`PIANO.md`, the rule of
//! the MS9132 bridges). The nearest, `ms9132_bridges.rs` and `ms9132_names.rs`,
//! play one bench each and are near the limit of lines.
#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::PanelError::{Ambiguous, OtherFamily, Transport};
use ip_panels::ms9132::Ms9132Kind;
use ip_transport::{DeviceInfo, TransportError};
use ms9::table::{BARE, Row, check, hid, name, row, video};

/// Two bridges, each with both interfaces.
fn pair(serials: [&str; 2], places: [&str; 2]) -> Vec<DeviceInfo> {
    let [a, b] = serials;
    let [p, q] = places;
    vec![hid(1, a, p), video(1, a, p), hid(2, b, q), video(2, b, q)]
}

fn single(serial: &str, of_hid: &str, of_video: &str) -> Vec<DeviceInfo> {
    vec![hid(1, serial, of_hid), video(1, serial, of_video)]
}

fn id(serial: &str, path: &str) -> String {
    format!(r"{BARE}{serial}\{path}")
}

/// A DS339 without serial number at p1 and a VMAX without one at p2.
fn mixed(mut row: Row) -> Row {
    row.edids = ["ds339", "vmax"];
    row
}

fn serialless() -> Vec<DeviceInfo> {
    pair(["", ""], ["p1", "p2"])
}

#[test]
fn a_ds339_and_a_vmax_without_serial_numbers_stay_apart() {
    // The VMAX beside is left out first, so the reservation of the other
    // driver, which saved the DS339, has nothing to choose between.
    let mut ds339 = mixed(row("bare name", serialless(), name(""), Ok(1)));
    ds339.reserved = vec![id("", "usb-1")];
    ds339.reserved_as = Some(Ms9132Kind::Vmax46);
    let wanted = Err(OtherFamily);
    let mut vmax = mixed(row(
        "VMAX saved with the DS339",
        serialless(),
        id("", "usb-1"),
        wanted,
    ));
    vmax.kind = Ms9132Kind::Vmax46;
    vmax.reserved = vec![name("")];
    check(vec![ds339, vmax]);
}

#[test]
fn a_name_of_a_bridge_not_surely_put_together_opens_nothing() {
    let orphan = vec![
        hid(1, "SER1", "p1"),
        hid(2, "SER2", "-"),
        video(1, "", "p1"),
        video(2, "", "p2"),
    ];
    let orphan = row(
        "HID that no bridge surely has",
        orphan,
        name("SER2"),
        Err(Ambiguous),
    );
    let beside = vec![
        hid(1, "SER1", "-"),
        video(1, "SER1", "-"),
        hid(2, "SER2", "-"),
        video(2, "", "-"),
    ];
    let mut beside = row(
        "never the VMAX beside",
        beside,
        name("SER2"),
        Err(Ambiguous),
    );
    beside.edids = ["vmax", "ds339"];
    check(vec![orphan, beside]);
}

#[test]
fn a_homonym_that_cannot_be_judged_is_not_passed_over() {
    let driverless = vec![
        hid(1, "SAME", "p1"),
        video(1, "SAME", "p1"),
        hid(2, "SAME", "p2"),
    ];
    let driverless = row("homonym without video", driverless, name("SAME"), Ok(1));
    let twins = pair(["SAME", "SAME"], ["p1", "p2"]);
    let denied = Err(Transport(TransportError::AccessDenied));
    let mut broken = row("homonym that does not open", twins, name("SAME"), denied);
    broken.broken = true;
    check(vec![driverless, broken]);
}

#[test]
fn the_named_bridge_is_not_replaced_when_it_cannot_be_driven() {
    let both = || pair(["SER1", "SER2"], ["p1", "p2"]);
    let denied = Err(Transport(TransportError::AccessDenied));
    let mut broken = row("the named one does not open", both(), name("SER1"), denied);
    broken.broken = true;
    let mut foreign = row(
        "the named one is a VMAX",
        both(),
        name("SER1"),
        Err(OtherFamily),
    );
    foreign.edids = ["vmax", "ds339"];
    check(vec![broken, foreign]);
}

#[test]
fn an_edid_of_no_family_does_not_stop_the_named_bridge() {
    let one = |what, block| {
        let mut row = row(what, single("SER1", "p1", "p1"), name("SER1"), Ok(1));
        row.edids = [block, "ds339"];
        row
    };
    let twins = |what, edids, wanted| {
        let both = pair(["SAME", "SAME"], ["p1", "p2"]);
        let mut row = row(what, both, name("SAME"), wanted);
        row.edids = edids;
        row
    };
    let mut v360 = one("a Valkyrie is of another family", "v360");
    v360.expected = Err(OtherFamily);
    check(vec![
        one("EDID that cannot be read", "zeros"),
        one("probe that gets no reply", "silent"),
        v360,
        twins("a VMAX and one unread", ["vmax", "zeros"], Ok(2)),
        twins("two unread", ["zeros", "zeros"], Err(Ambiguous)),
        twins(
            "one of the family and one unread",
            ["zeros", "ds339"],
            Ok(2),
        ),
    ]);
}
