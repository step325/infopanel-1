//! The names of the monitors: labels and map of friendly names observed with
//! tools/oracle/monitors; the decoding of the buffers of Windows is our own.

#![allow(clippy::unwrap_used)]

mod common;

use common::{layout, monitor, number, rows};
use ip_platform::{apply_friendly_names, from_wide, picker_order};

#[test]
fn labels_and_their_order_are_those_of_the_original_picker() {
    for name in ["one", "primary-second", "three"] {
        let monitors = layout(name);
        let expected: Vec<(usize, &str)> = rows("label")
            .into_iter()
            .filter(|row| row[0] == name)
            .map(|row| (number(row[1]) as usize, row[2]))
            .collect();
        let listed: Vec<(usize, String)> = picker_order(&monitors)
            .into_iter()
            .map(|found| {
                let index = monitors.iter().position(|m| m == found).unwrap();
                (index, found.label())
            })
            .collect();
        let listed: Vec<(usize, &str)> = listed.iter().map(|(i, l)| (*i, l.as_str())).collect();
        assert_eq!(listed, expected, "{name}");
    }
}

#[test]
fn friendly_names_are_matched_as_the_original_maps_them() {
    let pairs: Vec<(String, String)> = rows("found")
        .into_iter()
        .map(|row| (row[0].to_owned(), row.get(1).unwrap_or(&"").to_string()))
        .collect();
    let mut monitors: Vec<_> = (1..=4)
        .map(|n| monitor(&format!(r"\\.\DISPLAY{n}"), 0, 0, 10, 10))
        .collect();
    apply_friendly_names(&mut monitors, &pairs);

    let named = rows("named");
    for found in &monitors {
        let expected = named.iter().find(|row| row[0] == found.device_name);
        assert_eq!(found.friendly_name.as_deref(), expected.map(|row| row[1]));
    }
    assert_eq!(
        monitors
            .iter()
            .filter(|m| m.friendly_name.is_some())
            .count(),
        named.len()
    );
}

#[test]
fn a_buffer_of_windows_ends_at_its_first_nul() {
    assert_eq!(from_wide(&[0x41, 0xB0, 0, 0x42]), "A°");
    assert_eq!(from_wide(&[0x41, 0x42]), "AB");
    assert_eq!(from_wide(&[]), "");
}

#[test]
fn the_scale_is_the_dpi_over_96() {
    let mut found = monitor("A", 0, 0, 10, 10);
    assert_eq!(found.scale(), 1.0);
    found.dpi = 144;
    assert_eq!(found.scale(), 1.5);
}
