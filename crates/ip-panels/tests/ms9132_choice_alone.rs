//! The rows of the decision table of `ms9132_choice.rs`, at its limit of
//! lines, for bridges without serial number, in use or of no saved name.
#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::PanelError::{Ambiguous, Busy, NotFound, OtherFamily};
use ip_transport::DeviceInfo;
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

#[test]
fn a_bridge_without_serial_number_answers_to_the_name_of_the_c_sharp() {
    let places = [
        ["p1", "p1"],
        ["p1", "-"],
        ["-", "p1"],
        ["-", "-"],
        ["", "p1"],
    ];
    let mut rows: Vec<Row> = places
        .iter()
        .map(|[h, v]| row("one serialless DS339", single("", h, v), name(""), Ok(1)))
        .collect();
    let mut listed = row(
        "beside the driver of the list entry",
        single("", "p1", "p1"),
        name(""),
        Err(Busy),
    );
    listed.reserved = vec![id("", "usb-1")];
    let mut second = row(
        "the list entry holds it",
        single("", "p1", "p1"),
        name(""),
        Err(Busy),
    );
    second.held = Some(id("", "usb-1"));
    let two = |places| pair(["", ""], places);
    rows.extend([
        listed,
        second,
        row(
            "two serialless DS339",
            two(["p1", "p2"]),
            name(""),
            Err(Ambiguous),
        ),
        row(
            "two serialless without places",
            two(["-", "-"]),
            name(""),
            Err(Ambiguous),
        ),
    ]);
    check(rows);
}

#[test]
fn a_panel_in_use_is_never_replaced_by_another() {
    let mut held = row(
        "own bridge held",
        pair(["SER1", "SER2"], ["p1", "p2"]),
        name("SER1"),
        Err(Busy),
    );
    held.held = Some(name("SER1"));
    let mut twin = row(
        "one of two homonyms held",
        pair(["SAME", "SAME"], ["p1", "p2"]),
        name("SAME"),
        Ok(2),
    );
    twin.held = Some(id("SAME", "usb-1"));
    twin.reserved = vec![id("SAME", "usb-1")];
    check(vec![held, twin]);
}

#[test]
fn a_name_of_no_bridge_is_taken_by_the_only_one_of_the_family() {
    let gone = || name("GONE");
    let one = || single("SER1", "p1", "p1");
    let fits = row("only bridge", one(), gone(), Ok(1));
    let mut other = row("only bridge, a VMAX", one(), gone(), Err(OtherFamily));
    other.edids = ["vmax", "ds339"];
    let mut unread = row("only bridge, EDID unread", one(), gone(), Ok(1));
    unread.edids = ["zeros", "ds339"];
    let mut reserved = row(
        "only bridge, of another driver",
        one(),
        gone(),
        Err(NotFound),
    );
    reserved.reserved = vec![name("SER1")];
    let mut held = row("only bridge, held", one(), gone(), Err(NotFound));
    held.held = Some(name("SER1"));
    let both = || pair(["SER1", "SER2"], ["p1", "p2"]);
    let two = row("two bridges alike", both(), gone(), Err(NotFound));
    let mut mixed = row(
        "two bridges, one of the family",
        both(),
        gone(),
        Err(NotFound),
    );
    mixed.edids = ["ds339", "vmax"];
    let hidden = vec![
        hid(1, "SER1", "p1"),
        hid(2, "SER2", "-"),
        video(1, "", "p1"),
    ];
    let hidden = row(
        "second bridge seen by an orphan HID",
        hidden,
        gone(),
        Err(NotFound),
    );
    check(vec![
        fits, other, unread, reserved, held, two, mixed, hidden,
    ]);
}
