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
fn a_bridge_another_driver_saved_is_not_taken_when_its_twin_is_gone() {
    // The first DS339 is unplugged: the one left is that of the second driver.
    let left = || {
        let mut listed = by_parent();
        listed.drain(..2);
        listed
    };
    let wanted = Err(Busy);
    let mut unplugged = row(
        "the twin of an unplugged panel",
        left(),
        name("SAME"),
        wanted,
    );
    unplugged.reserved = vec![SECOND.into()];
    let mut other = row(
        "saved by a driver of the other panel",
        left(),
        name("SAME"),
        Ok(2),
    );
    other.reserved = vec![SECOND.into()];
    other.reserved_as = Some(VMAX);
    let one = || vec![hid(1, "SER1", "p1"), video(1, "SER1", "p1")];
    let exact = format!(r"{BARE}SER1\usb-1");
    let mut precise = row("the more precise of two entries", one(), exact, Ok(1));
    precise.reserved = vec![name("SER1")];
    check(vec![unplugged, other, precise]);
}

#[test]
fn a_bridge_in_use_by_the_other_panel_is_left_out() {
    let sizes = ["480x480", "vmax"];
    check(vec![
        beside(
            "the VMAX after a DS339 of a third size",
            [VMAX, DS339],
            sizes,
            2,
        ),
        beside(
            "a DS339 of a third size after the VMAX",
            [DS339, VMAX],
            sizes,
            1,
        ),
    ]);
}

#[test]
fn a_bridge_known_to_be_of_the_driver_is_busy_and_not_lent() {
    // A DS339 driver runs the mute VMAX, alone; a DS339 of a third size then
    // comes in. The VMAX driver knows its own panel by what the startup read.
    let edids = ["mute-vmax", "480x480"];
    let mut own = beside("its own, run by a DS339 driver", [VMAX, DS339], edids, 0);
    own.expected = Err(Busy);
    own.held_sees = Some(twins()[..2].to_vec());
    check(vec![own]);
}

#[test]
fn two_entries_that_name_the_interfaces_of_one_bridge_do_not_shut_it_out() {
    let one = || vec![hid(1, "SER1", "p1"), video(1, "SER1", "p1")];
    let by_hid = r"HID\VID_345F&PID_9132\SER1\hid-1".to_owned();
    let by_video = format!(r"{BARE}SER1\usb-1");
    let mut first = row(
        "the first of two precise entries",
        one(),
        by_hid.clone(),
        Ok(1),
    );
    first.reserved = vec![by_video.clone()];
    let mut second = row("the second, the panel in use", one(), by_hid, Err(Busy));
    second.reserved = vec![by_video.clone()];
    second.held = Some(by_video);
    check(vec![first, second]);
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
