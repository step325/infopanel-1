//! Bounds and robustness of the parser: expectations deduced from analysis 04, sections
//! 3.2 and 6.3, not from the C# program, which trusts the header.

mod common;

use common::{DEAD, GROUP, Group, HEADER, READING, block, put_u32, row};
use ip_sensors::hwinfo::{CodePage, Header, LayoutError, Region, parse};
use ip_sensors::{HwInfoKey, SensorId};

const ONE: [Group; 1] = [Group { id: 7, instance: 0 }];

fn patched(at: usize, value: u32) -> Result<(), LayoutError> {
    let mut bytes = block(&ONE, &[row(0, 1, "a", 1.0)]);
    put_u32(&mut bytes, at, value);
    parse(&bytes, CodePage::default()).map(|_| ())
}

#[test]
fn a_buffer_shorter_than_the_header_is_an_error() {
    let error = parse(&[0; 43], CodePage::default()).unwrap_err();

    assert_eq!(error, LayoutError::TooShort { len: 43 });
}

#[test]
fn dead_memory_is_reported_whatever_follows() {
    assert_eq!(patched(0, DEAD), Err(LayoutError::Dead));
}

#[test]
fn short_strides_are_refused() {
    let short_group = patched(24, GROUP as u32 - 1);
    let short_reading = patched(36, READING as u32 - 1);

    assert!(matches!(
        short_group,
        Err(LayoutError::StrideTooSmall {
            region: Region::Sensors,
            ..
        })
    ));
    assert!(matches!(
        short_reading,
        Err(LayoutError::StrideTooSmall {
            region: Region::Readings,
            ..
        })
    ));
}

#[test]
fn regions_must_stay_inside_the_buffer_and_after_the_header() {
    for at in [20, 32] {
        assert!(matches!(
            patched(at, 1 << 20),
            Err(LayoutError::OutOfBounds { .. })
        ));
        assert!(matches!(
            patched(at, 8),
            Err(LayoutError::InsideHeader { .. })
        ));
    }
    for at in [28, 40] {
        assert!(matches!(
            patched(at, 3),
            Err(LayoutError::OutOfBounds { .. })
        ));
    }
}

#[test]
fn absurd_numbers_are_refused_without_overflow() {
    for at in [28, 40] {
        assert!(matches!(
            patched(at, u32::MAX),
            Err(LayoutError::TooMany { .. })
        ));
    }
    for at in [20, 24, 32, 36] {
        assert!(matches!(
            patched(at, u32::MAX),
            Err(LayoutError::TooLarge { .. })
        ));
    }
}

#[test]
fn the_header_alone_tells_how_much_to_copy() {
    let bytes = block(&ONE, &[row(0, 1, "a", 1.0)]);

    let header = Header::parse(&bytes[..HEADER]).unwrap();

    assert_eq!(header.required_len(), bytes.len());
}

#[test]
fn a_cut_copy_is_an_error_at_every_length() {
    let bytes = block(&ONE, &[row(0, 1, "a", 1.0)]);

    for len in 0..bytes.len() {
        assert!(parse(&bytes[..len], CodePage::default()).is_err(), "{len}");
    }
}

#[test]
fn memory_not_filled_yet_is_empty_and_the_next_parse_sees_the_groups() {
    let mut empty = vec![0; HEADER];
    put_u32(&mut empty, 0, common::LIVE);

    let before = parse(&empty, CodePage::default()).unwrap();
    let after = parse(&block(&ONE, &[row(0, 1, "a", 1.0)]), CodePage::default()).unwrap();

    assert!(before.entries(HwInfoKey::LOCAL).is_empty());
    assert_eq!(after.entries(HwInfoKey::LOCAL).len(), 1);
}

#[test]
fn a_reading_without_its_group_is_skipped_and_the_others_stay() {
    let rows = [
        row(0, 1, "a", 1.0),
        row(9, 2, "lost", 2.0),
        row(0, 3, "c", 3.0),
    ];

    let entries = parse(&block(&ONE, &rows), CodePage::default())
        .unwrap()
        .entries(2);

    let names: Vec<&str> = entries.iter().map(|(_, r)| &*r.name).collect();
    assert_eq!(names, ["a", "c"]);
    let SensorId::HwInfo(key) = &entries[0].0 else {
        panic!("HWiNFO id expected");
    };
    assert_eq!(
        *key,
        HwInfoKey {
            remote: 2,
            id: 7,
            instance: 0,
            entry: 1
        }
    );
}

#[test]
fn a_group_added_later_is_seen_because_groups_are_read_every_time() {
    let groups = [ONE[0], Group { id: 8, instance: 0 }];

    let layout = parse(
        &block(&groups, &[row(1, 1, "new", 1.0)]),
        CodePage::default(),
    )
    .unwrap();

    assert_eq!(layout.entries(HwInfoKey::LOCAL).len(), 1);
}
