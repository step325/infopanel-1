//! PanelLink and StatusLink messages, model table and brightness curve. Every
//! expected value is observed: the original C# run by `tools/oracle/beada`.
#![cfg(feature = "beada")]
#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

mod common;

use common::{text, unhex, vectors};
use ip_panels::beada::{
    BeadaModel, MODELS, PanelLinkKind, StatusLinkKind, backlight_level, format_string, panel_link,
    status_link,
};

const MESSAGES: &str = include_str!("data/messages.txt");

fn status_kind(code: &str) -> StatusLinkKind {
    use StatusLinkKind::*;
    let all = [
        GetPanelInfo,
        PanelLinkReset,
        SetBacklight,
        PushStorage,
        GetTime,
        SetTime,
    ];
    all[code.parse::<usize>().unwrap() - 1]
}

fn panel_kind(code: &str) -> PanelLinkKind {
    use PanelLinkKind::*;
    let all = [
        LegacyCommand1,
        LegacyCommand2,
        ResetDisplay,
        ClearScreen,
        StartMediaStream,
        EndMediaStream,
    ];
    all[code.parse::<usize>().unwrap() - 1]
}

#[test]
fn status_link_messages_are_those_of_the_csharp() {
    let mut checked = 0;
    for line in vectors(MESSAGES).iter().filter(|line| line[0] == "status") {
        let built = status_link(status_kind(line[1]), &unhex(line[2])).unwrap();
        assert_eq!(
            built,
            unhex(line[3]),
            "type {} payload {}",
            line[1],
            line[2]
        );
        checked += 1;
    }
    assert_eq!(checked, 11);
}

#[test]
fn panel_link_messages_are_those_of_the_csharp() {
    let mut checked = 0;
    for line in vectors(MESSAGES).iter().filter(|line| line[0] == "panel") {
        let built = panel_link(panel_kind(line[1]), &text(line[2])).unwrap();
        assert_eq!(
            built.to_vec(),
            unhex(line[3]),
            "type {} of {}",
            line[1],
            line[2]
        );
        checked += 1;
    }
    assert_eq!(checked, 24);
}

// Deduced from `PanelLinkMessage.cs:40`: the C# throws past 256 bytes, and only
// for the two types that carry the format.
#[test]
fn a_format_longer_than_its_field_is_refused() {
    let long = "x".repeat(257);
    assert!(panel_link(PanelLinkKind::StartMediaStream, &long).is_err());
    assert!(panel_link(PanelLinkKind::LegacyCommand1, &long).is_err());
    assert!(panel_link(PanelLinkKind::EndMediaStream, &long).is_ok());
}

// Deduced from the field sizes: the total length is 16 bits wide.
#[test]
fn a_status_payload_that_overflows_the_length_field_is_refused() {
    let payload = vec![0; usize::from(u16::MAX) - 19];
    assert!(status_link(StatusLinkKind::SetBacklight, &payload).is_err());
}

#[test]
fn the_format_string_depends_on_the_write_through_mode() {
    for line in include_str!("data/formats.txt").lines() {
        let (mode, expected) = line.split_once(' ').unwrap();
        let write_through = mode == "1";
        let size = if write_through {
            (480, 1280)
        } else {
            (100, 200)
        };
        assert_eq!(format_string(write_through, size.0, size.1), expected);
    }
}

#[test]
fn the_model_table_is_the_database_of_the_csharp() {
    let lines: Vec<_> = MODELS
        .iter()
        .map(|m| {
            let (code, name, kind) = (m.code, m.name, m.enum_name);
            format!(
                "{code} {kind} {name} {} {} {} {}",
                m.width, m.height, m.width_mm, m.height_mm
            )
        })
        .collect();
    let expected: Vec<_> = include_str!("data/models.txt").lines().collect();
    assert_eq!(lines, expected);
}

#[test]
fn a_code_outside_the_table_is_no_model() {
    assert_eq!(BeadaModel::by_code(2).unwrap().enum_name, "Model6");
    assert!(BeadaModel::by_code(1).is_none());
    assert!(BeadaModel::by_code(5).is_none());
    assert!(BeadaModel::by_code(255).is_none());
}

#[test]
fn panel_link_version_1_maps_the_brightness_onto_25_to_100() {
    let table = vectors(include_str!("data/brightness.txt"));
    assert_eq!(table.len(), 101);
    for line in table {
        let percent: u8 = line[0].parse().unwrap();
        assert_eq!(backlight_level(1, percent).to_string(), line[1]);
        assert_eq!(backlight_level(2, percent), percent);
    }
}

// Deduced: the C# does not limit the value read from the file; we do.
#[test]
fn a_brightness_above_100_counts_as_100() {
    assert_eq!(backlight_level(1, 255), 100);
    assert_eq!(backlight_level(2, 101), 100);
}
