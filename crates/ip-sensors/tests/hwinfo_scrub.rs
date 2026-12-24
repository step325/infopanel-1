//! Masking names that are not ASCII, or in a memory that cannot be understood. HWiNFO
//! writes the historic fields in the ANSI code page and may add UTF-8 copies after them.

#![allow(clippy::unwrap_used)]

mod common;

use common::monitor::LOCAL;
use common::sample::{Temp, holds};
use common::{READING, pc, put_u32};
use ip_sensors::hwinfo::{FakeSource, Sample, SampleReport, save_sample};

/// Appends `tail` inside the stride of the only reading, as newer HWiNFO versions do.
fn with_tail(mut bytes: Vec<u8>, tail: &[u8]) -> Vec<u8> {
    let mut tail = tail.to_vec();
    tail.resize(64, 0);
    put_u32(&mut bytes, 36, (READING + tail.len()) as u32);
    bytes.extend(tail);
    bytes
}

/// Saves a sample and gives back the report and the bytes of one connection.
fn saved(mut source: FakeSource, name: &str, remote: i32) -> (SampleReport, Vec<u8>) {
    let file = Temp::new(name);
    let report = save_sample(&mut source, &file.0).unwrap();
    let memories = Sample::load(&file.0).unwrap().memories;
    let (_, bytes) = memories.into_iter().find(|(r, _)| *r == remote).unwrap();
    (report, bytes)
}

#[test]
fn a_private_name_with_accents_is_masked_in_ansi_and_in_utf_8() {
    let source = FakeSource::new().with_private_name("PC-NICOLÒ");
    // Windows-1252: \xD2 is the upper case letter, \xF2 the lower case one.
    let tail = ["PC-NICOLÒ pc-nicolò ".as_bytes(), b"pc-nicol\xF2"].concat();
    source.set(LOCAL, with_tail(pc("a", 1.0), &tail));
    let mut bytes = pc("a", 1.0);
    bytes[common::HEADER + 8..common::HEADER + 17].copy_from_slice(b"PC-NICOL\xD2");
    source.set(1, bytes);

    let (report, local) = saved(source.clone(), "accent-local", LOCAL);
    let (_, remote) = saved(source, "accent-remote", 1);

    assert!(report.not_cleaned.is_empty());
    for secret in ["PC-NICOLÒ", "pc-nicolò"] {
        assert!(!holds(&local, secret), "{secret}");
    }
    assert!(!holds(&local, b"pc-nicol\xF2"));
    assert!(!holds(&remote, b"PC-NICOL\xD2"));
}

#[test]
fn a_private_name_is_looked_for_in_the_code_page_of_the_pc() {
    // "ПК-ИВАН" in Windows-1251.
    let ansi = b"\xCF\xCA-\xC8\xC2\xC0\xCD";
    let source = FakeSource::new()
        .with_code_page(1251)
        .with_private_name("ПК-ИВАН");
    source.set(LOCAL, with_tail(pc("a", 1.0), ansi));

    let (_, bytes) = saved(source, "cyrillic", LOCAL);

    assert!(!holds(&bytes, ansi));
}

#[test]
fn a_name_read_from_an_ansi_field_is_masked_in_its_utf_8_copies_too() {
    let source = FakeSource::new();
    source.set(LOCAL, pc("a", 1.0));
    let mut group = pc("a", 1.0);
    let at = common::HEADER + 8;
    group[at..at + 18].copy_from_slice(b"[PC-NICOL\xD2] System");
    source.set(1, with_tail(group, "[PC-NICOLÒ] System".as_bytes()));

    let (report, bytes) = saved(source, "utf8-copy", 1);

    assert!(report.not_cleaned.is_empty());
    assert!(!holds(&bytes, b"PC-NICOL\xD2"));
    assert!(!holds(&bytes, "PC-NICOLÒ"));
    assert!(holds(&bytes, b"[xxxxxxxxx] System"));
    assert!(holds(&bytes, "[xxxxxxxxxx] System"));
}

#[test]
fn the_names_of_this_pc_are_masked_even_in_a_memory_not_understood() {
    let mut memory = pc("[OFFICE-PC] System", 1.0);
    put_u32(&mut memory, 36, 8);
    let source = FakeSource::new().with_private_name("OFFICE-PC");
    source.set(LOCAL, memory.clone());

    let (report, bytes) = saved(source, "broken", LOCAL);

    assert_eq!(report.not_cleaned, [LOCAL]);
    assert!(!holds(&bytes, "OFFICE-PC"));
    assert_eq!(bytes.len(), memory.len());
    assert_eq!(bytes[..common::HEADER], memory[..common::HEADER]);
}
