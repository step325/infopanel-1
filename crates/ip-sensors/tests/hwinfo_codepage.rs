//! String decoding. The tables come from .NET (oracle); Windows itself was not observed.

mod common;

use common::{Group, block, row, rows};
use ip_sensors::hwinfo::{CodePage, parse};

const TABLES: &str = include_str!("data/code_pages.tsv");

#[test]
fn oracle_single_byte_pages_match_dotnet_where_the_byte_is_defined() {
    let pages = rows(TABLES, "single");
    assert_eq!(pages.len(), 10);

    for fields in pages {
        let page = CodePage::from_number(fields[1].parse().unwrap()).unwrap();
        let mut differences = Vec::new();
        for (byte, point) in fields[2].split(' ').enumerate().skip(1) {
            let dotnet = u32::from_str_radix(point, 16).unwrap();
            // Unassigned bytes: .NET answers a private use character, never met in names.
            let unassigned = (0xE000..=0xF8FF).contains(&dotnet);
            let ours = page.decode(&[byte as u8]).chars().next().map(u32::from);
            if !unassigned && ours != Some(dotnet) {
                differences.push((byte, ours, dotnet));
            }
        }
        assert_eq!(differences, [], "code page {}", fields[1]);
    }
}

#[test]
fn oracle_multi_byte_pages_match_dotnet() {
    for fields in rows(TABLES, "multi") {
        let page = CodePage::from_number(fields[1].parse().unwrap()).unwrap();
        let bytes: Vec<u8> = (0..fields[2].len() / 2)
            .map(|i| u8::from_str_radix(&fields[2][i * 2..i * 2 + 2], 16).unwrap())
            .collect();

        assert_eq!(&*page.decode(&bytes), fields[3], "code page {}", fields[1]);
    }
}

#[test]
fn text_stops_at_the_first_nul() {
    assert_eq!(&*CodePage::default().decode(b"RPM\0junk"), "RPM");
}

#[test]
fn a_byte_order_mark_is_not_interpreted() {
    let decoded = CodePage::default().decode(&[0xEF, 0xBB, 0xBF]);

    assert_eq!(decoded.chars().count(), 3);
}

#[test]
fn the_code_page_is_configurable() {
    let groups = [Group { id: 1, instance: 0 }];
    let mut bytes = block(&groups, &[row(0, 1, "", 0.0)]);
    let name = bytes.len() - common::READING + 12;
    bytes[name] = 0xC0;

    let cyrillic = parse(&bytes, CodePage::from_number(1251).unwrap()).unwrap();
    let western = parse(&bytes, CodePage::default()).unwrap();

    assert_eq!(&*cyrillic.readings[0].name_default, "\u{410}");
    assert_eq!(&*western.readings[0].name_default, "\u{C0}");
}

#[test]
fn unknown_code_pages_are_refused() {
    assert!(CodePage::from_number(437).is_none());
    assert!(CodePage::from_number(0).is_none());
}
