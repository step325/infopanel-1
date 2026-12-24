//! Rows of the decision table for two bridges of one name: identifiers equal to
//! that name, both panels running, and what is left when none can be taken. The
//! nearest, `ms9132_choice_homonyms.rs`, has no room for them.
#![cfg(feature = "ms9132")]
#![allow(clippy::unwrap_used, reason = "tests")]

mod ms9;

use ip_panels::PanelError::{Ambiguous, Busy};
use ip_panels::ms9132::Ms9132Kind;
use ip_transport::DeviceInfo;
use ms9::table::{BARE, Row, check, hid, name, row, video};

const DS339: Ms9132Kind = Ms9132Kind::Ds339;
const VMAX: Ms9132Kind = Ms9132Kind::Vmax46;

/// The identifier of the parent device of the second bridge.
const SECOND: &str = r"USB\VID_345F&PID_9132\6&1a2b&0&2";

/// Two bridges of serial number `SAME`, at two places.
fn twins() -> Vec<DeviceInfo> {
    vec![
        hid(1, "SAME", "p1"),
        video(1, "SAME", "p1"),
        hid(2, "SAME", "p2"),
        video(2, "SAME", "p2"),
    ]
}

/// The same, each interface named by its parent device: for the first bridge
/// that is the name of the serial number.
fn by_parent() -> Vec<DeviceInfo> {
    let mut listed = twins();
    let ids = [name("SAME"), name("SAME"), SECOND.into(), SECOND.into()];
    for (info, id) in listed.iter_mut().zip(ids) {
        info.instance_id = id;
    }
    listed
}

#[test]
fn an_identifier_equal_to_the_saved_name_is_no_claim_of_another_driver() {
    let alone = row(
        "alone with the shared name",
        by_parent(),
        name("SAME"),
        Err(Ambiguous),
    );
    let mut first = row(
        "the other saved by parent",
        by_parent(),
        name("SAME"),
        Ok(1),
    );
    first.reserved = vec![SECOND.into()];
    let mut second = row("the one saved by parent", by_parent(), SECOND.into(), Ok(2));
    second.reserved = vec![name("SAME")];
    check(vec![alone, first, second]);
}

/// A driver of `kind` beside a running one of `holder`, both saved `SAME`.
fn beside(what: &'static str, kinds: [Ms9132Kind; 2], edids: [&'static str; 2], at: usize) -> Row {
    let [kind, holder] = kinds;
    let mut row = row(what, twins(), name("SAME"), Ok(at));
    row.kind = kind;
    row.edids = edids;
    row.held = Some(name("SAME"));
    row.held_as = Some(holder);
    row
}

#[test]
fn a_ds339_and_a_vmax_of_one_name_run_together() {
    let panels = ["ds339", "vmax"];
    let mut twin = beside(
        "a twin of the running DS339",
        [DS339, DS339],
        ["ds339", "ds339"],
        0,
    );
    twin.expected = Err(Busy);
    twin.held = Some(format!(r"{BARE}SAME\usb-1"));
    check(vec![
        beside("the VMAX after the DS339", [VMAX, DS339], panels, 2),
        beside("the DS339 after the VMAX", [DS339, VMAX], panels, 1),
        // The probe gets nothing: the family is that read at startup.
        beside("after a mute DS339", [VMAX, DS339], ["silent", "vmax"], 2),
        twin,
    ]);
}

#[test]
fn every_homonym_is_judged() {
    let orphan = vec![
        hid(1, "SAME", "p1"),
        video(1, "SAME", "p1"),
        hid(2, "SAME", "-"),
    ];
    let orphan = row("a HID of no bridge", orphan, name("SAME"), Err(Ambiguous));
    let unseen = vec![hid(1, "", "p1"), video(1, "", "p1"), video(2, "SER2", "p2")];
    let unseen = row("a video alone with a serial", unseen, name(""), Ok(1));
    let listed = vec![
        hid(1, "", "p1"),
        video(1, "", "p1"),
        hid(2, "", "p2"),
        video(2, "", "p2"),
    ];
    let mut taken = row("all saved by others", listed, name(""), Err(Busy));
    taken.reserved = vec![format!(r"{BARE}\usb-1"), format!(r"{BARE}\usb-2")];
    check(vec![orphan, unseen, taken]);
}
