//! The reply to `GetPanelInfo` and the recognition of a saved panel, observed by
//! `tools/oracle/beada` on the original parser and `IsMatching`.
#![cfg(feature = "beada")]

mod common;

use common::{hex, text, unhex, vectors};
use ip_panels::beada::{BeadaPanelInfo, matches_saved, parse_panel_info};

fn describe(info: Option<BeadaPanelInfo>) -> String {
    let Some(i) = info else {
        return "null".to_owned();
    };
    let serial = match i.serial_number.is_empty() {
        true => "-".to_owned(),
        false => hex(i.serial_number.as_bytes()),
    };
    format!(
        "{} {} {} {} {} {} {} {} {} {} {serial}",
        i.firmware_version,
        i.panel_link_version,
        i.status_link_version,
        i.platform,
        i.model.code,
        i.resolution_x,
        i.resolution_y,
        i.storage_size_kb,
        i.max_brightness,
        i.current_brightness,
    )
}

#[test]
fn replies_are_read_as_the_csharp_reads_them() {
    let cases = vectors(include_str!("data/parser.txt"));
    assert_eq!(cases.len(), 20);
    for case in cases {
        let parsed = parse_panel_info(&unhex(case[1]));
        assert_eq!(describe(parsed), case[2..].join(" "), "case {}", case[0]);
    }
}

#[test]
fn a_saved_panel_is_recognized_as_the_csharp_does() {
    let cases = vectors(include_str!("data/matching.txt"));
    assert_eq!(cases.len(), 45);
    for case in cases {
        let (saved, seen, serial) = (text(case[0]), text(case[1]), text(case[2]));
        let expected = case[3] == "1";
        assert_eq!(matches_saved(&saved, &seen, &serial), expected, "{case:?}");
    }
}
