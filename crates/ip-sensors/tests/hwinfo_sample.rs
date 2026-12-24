//! The diagnostic sample: saved from the memory, cleaned, read back and replayed.

#![allow(clippy::unwrap_used)]

mod common;

use std::path::PathBuf;
use std::sync::Arc;

use common::monitor::{LOCAL, now};
use common::{SAMPLE, block, name_group, pc, row};
use ip_sensors::SensorStore;
use ip_sensors::hwinfo::{CodePage, FakeSource, Monitor, Sample, SampleError, parse, save_sample};

/// A file in the temporary directory, removed at the end of the test.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        let file = format!("ip-sensors-{}-{name}.bin", std::process::id());
        Self(std::env::temp_dir().join(file))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn a_saved_sample_reads_back_with_code_page_and_remotes() {
    let file = Temp::new("round");
    let mut source = FakeSource::new().with_code_page(1251);
    source.set(LOCAL, pc("System: X", 1.0));
    source.set(1, pc("System: Y", 2.0));

    let report = save_sample(&mut source, &file.0).unwrap();
    let sample = Sample::load(&file.0).unwrap();

    assert_eq!(report.connections, [LOCAL, 1]);
    assert!(report.not_cleaned.is_empty());
    assert_eq!(sample.code_page, 1251);
    assert_eq!(sample.memories[0], (LOCAL, pc("System: X", 1.0)));
    assert_eq!(sample.memories[1], (1, pc("System: Y", 2.0)));
}

/// The bytes of `needle` occur somewhere in `bytes`.
fn holds(bytes: &[u8], needle: &str) -> bool {
    bytes.windows(needle.len()).any(|w| w == needle.as_bytes())
}

#[test]
fn computer_names_and_serial_numbers_are_masked_everywhere() {
    let file = Temp::new("clean");
    let groups = [
        common::Group { id: 1, instance: 0 },
        common::Group { id: 2, instance: 0 },
    ];
    let mut bytes = block(&groups, &[row(0, 1, "on OFFICE-PC", 1.0)]);
    name_group(&mut bytes, 0, b"[DESKTOP-AB12] System: ASUS");
    name_group(&mut bytes, 1, b"Drive: Samsung SSD 990 (S4EWNX0R123456)");
    // Newer versions append UTF-8 copies of the names after the historic fields, inside a
    // longer stride.
    let mut tail = b"S4EWNX0R123456 DESKTOP-AB12 office-pc".to_vec();
    tail.resize(64, 0);
    common::put_u32(&mut bytes, 36, (common::READING + tail.len()) as u32);
    bytes.extend(tail);
    let mut source = FakeSource::new().with_private_name("OFFICE-PC");
    source.set(LOCAL, bytes.clone());

    save_sample(&mut source, &file.0).unwrap();
    let saved = Sample::load(&file.0).unwrap().memories.remove(0).1;

    // Windows gives the computer name in upper case; other texts may not.
    for secret in ["DESKTOP-AB12", "S4EWNX0R123456", "OFFICE-PC", "office-pc"] {
        assert!(!holds(&saved, secret), "{secret}");
    }
    assert!(holds(&saved, "[xxxxxxxxxxxx] System: ASUS"));
    assert!(holds(&saved, "Drive: Samsung SSD 990 (xxxxxxxxxxxxxx)"));
    assert_eq!(saved.len(), bytes.len());
}

#[test]
fn ordinary_parentheses_and_brackets_stay() {
    let file = Temp::new("keep");
    let name = "CPU [#0]: Intel(R) Ethernet (i225-V)";
    let mut source = FakeSource::new();
    source.set(LOCAL, pc(name, 1.0));

    save_sample(&mut source, &file.0).unwrap();

    let saved = Sample::load(&file.0).unwrap().memories.remove(0).1;
    assert_eq!(saved, pc(name, 1.0));
}

#[test]
fn brackets_chosen_by_the_user_and_the_header_are_left_alone() {
    let file = Temp::new("custom");
    let mut bytes = pc("CPU package", 1.0);
    // The custom name of the group: the user's own text, not a computer name.
    let custom = common::HEADER + 136;
    bytes[custom..custom + 9].copy_from_slice(b"[CPU] one");
    // "HWiS" is also the signature of the live memory.
    let mut source = FakeSource::new().with_private_name("HWiS");
    source.set(LOCAL, bytes.clone());

    save_sample(&mut source, &file.0).unwrap();

    let saved = Sample::load(&file.0).unwrap().memories.remove(0).1;
    assert_eq!(saved, bytes);
}

#[test]
fn memory_that_cannot_be_understood_is_saved_as_it_is() {
    let file = Temp::new("raw");
    let mut source = FakeSource::new();
    source.set(LOCAL, b"not HWiNFO at all".to_vec());

    let report = save_sample(&mut source, &file.0).unwrap();

    assert_eq!(report.not_cleaned, [LOCAL]);
    let sample = Sample::load(&file.0).unwrap();
    assert_eq!(sample.memories, [(LOCAL, b"not HWiNFO at all".to_vec())]);
}

#[test]
fn without_hwinfo_there_is_nothing_to_save() {
    let file = Temp::new("none");

    let result = save_sample(&mut FakeSource::new(), &file.0);

    assert!(matches!(result, Err(SampleError::Open(_))));
    assert!(!file.0.exists());
}

#[test]
fn damaged_files_are_errors() {
    let file = Temp::new("damaged");
    let mut source = FakeSource::new();
    source.set(LOCAL, pc("a", 1.0));
    save_sample(&mut source, &file.0).unwrap();
    let good = std::fs::read(&file.0).unwrap();
    let mut huge = good.clone();
    huge[20..24].copy_from_slice(&u32::MAX.to_le_bytes());
    let mut many = good.clone();
    many[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    let mut longer = good.clone();
    longer.push(0);

    for bytes in [
        b"nonsense".to_vec(),
        good[..good.len() - 1].to_vec(),
        huge,
        many,
        longer,
    ] {
        std::fs::write(&file.0, bytes).unwrap();
        assert!(matches!(Sample::load(&file.0), Err(SampleError::Format)));
    }
}

#[test]
fn the_oracle_block_survives_cleaning_and_replays_through_the_monitor() {
    let file = Temp::new("oracle");
    let mut source = FakeSource::new();
    source.set(LOCAL, SAMPLE.to_vec());
    save_sample(&mut source, &file.0).unwrap();
    let store = Arc::new(SensorStore::new());
    let replay = Sample::load(&file.0).unwrap().source();

    Monitor::new(replay, Arc::clone(&store)).tick();

    let expected = parse(SAMPLE, CodePage::default()).unwrap();
    let count = store
        .snapshot()
        .block(&ip_sensors::BlockKey::HwInfo(LOCAL))
        .count();
    assert_eq!(count, expected.entries(LOCAL).len());
}

#[test]
fn the_demo_source_has_sensors_to_develop_with() {
    let store = Arc::new(SensorStore::new());

    Monitor::new(FakeSource::demo(), Arc::clone(&store)).tick();

    assert!(store.snapshot().hwinfo_available());
    assert_eq!(now(&store, LOCAL), Some(45.0));
}
