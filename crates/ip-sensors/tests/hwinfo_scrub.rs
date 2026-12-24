//! Masking names that are not ASCII, or in a memory that cannot be understood. HWiNFO
//! writes the historic fields in the ANSI code page and may add UTF-8 copies after them.

#![allow(clippy::unwrap_used)]

mod common;

use common::monitor::LOCAL;
use common::sample::{Temp, holds};
use common::{READING, pc, put_u32};
use ip_sensors::hwinfo::{FakeSource, Sample, SampleReport, Uncleaned, save_sample};

/// Appends `tail` inside the stride of the only reading, as newer HWiNFO versions do.
fn with_tail(mut bytes: Vec<u8>, tail: &[u8]) -> Vec<u8> {
    let mut tail = tail.to_vec();
    tail.resize(64, 0);
    put_u32(&mut bytes, 36, (READING + tail.len()) as u32);
    bytes.extend(tail);
    bytes
}

/// Saves a sample and gives back the report and the bytes of one connection.
fn saved(source: FakeSource, name: &str, remote: i32) -> (SampleReport, Vec<u8>) {
    saved_with(source, name, remote, Uncleaned::Drop)
}

fn saved_with(
    mut source: FakeSource,
    name: &str,
    remote: i32,
    uncleaned: Uncleaned,
) -> (SampleReport, Vec<u8>) {
    let file = Temp::new(name);
    let report = save_sample(&mut source, &file.0, uncleaned).unwrap();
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

/// Only some letters in another case: neither the all lower nor the all upper form.
#[test]
fn accented_letters_are_matched_whatever_their_case() {
    let source = FakeSource::new().with_private_name("ÉLODIE-ÒM");
    let tail = ["Élodie-òm ".as_bytes(), b"\xC9lodie-\xF2M"].concat();
    source.set(LOCAL, with_tail(pc("a", 1.0), &tail));

    let (_, bytes) = saved(source, "mixed-case", LOCAL);

    assert!(!holds(&bytes, "Élodie-òm"));
    assert!(!holds(&bytes, b"\xC9lodie-\xF2M"));
}

#[test]
fn a_name_the_code_page_cannot_write_is_reported() {
    for code_page in [1252, 437] {
        let source = FakeSource::new()
            .with_code_page(code_page)
            .with_private_name("ПК-ИВАН")
            .with_private_name("OFFICE-PC");
        source.set(LOCAL, pc("on пк-иван", 1.0));

        let (report, bytes) = saved(source, "unencodable", LOCAL);

        assert_eq!(report.names_not_cleaned, ["ПК-ИВАН"]);
        assert!(!holds(&bytes, "пк-иван"));
    }
}

#[test]
fn texts_in_parentheses_left_alone_are_listed() {
    let source = FakeSource::new();
    source.set(LOCAL, pc("Intel(R) Ethernet (i225-V) (WD AB 1", 1.0));
    source.set(1, pc("Intel(R) Ethernet (i225-V)", 1.0));

    let (report, _) = saved(source, "skipped", LOCAL);

    assert_eq!(report.skipped, ["i225-V", "WD AB 1"]);
}

#[test]
fn any_text_in_parentheses_of_a_disk_is_masked() {
    for (name, masked) in [
        ("Drive: X (AB12", "Drive: X (xxxx"),
        ("S.M.A.R.T.: Y (WD WX 12)", "S.M.A.R.T.: Y (xxxxxxxx)"),
        ("Drive: Z (Q7)", "Drive: Z (xx)"),
        ("Drive: W(TM) (ABCDEFGHJK)", "Drive: W(TM) (xxxxxxxxxx)"),
        ("Drive: V(R) (a (b) c)", "Drive: V(R) (xxxxxxx)"),
        ("GPU (SN12345678", "GPU (xxxxxxxxxx"),
    ] {
        let source = FakeSource::new();
        source.set(LOCAL, pc(name, 1.0));

        let (_, bytes) = saved(source, "parentheses", LOCAL);

        assert_eq!(bytes, pc(masked, 1.0), "{name}");
    }
}

#[test]
fn a_dead_memory_is_cut_to_its_header_and_a_short_one_is_masked_too() {
    let mut dead = pc("OFFICE-PC", 1.0);
    put_u32(&mut dead, 0, common::DEAD);
    let source = FakeSource::new().with_private_name("OFFICE-PC");
    source.set(LOCAL, dead.clone());
    source.set(1, b"by OFFICE-PC".to_vec());

    let (report, local) = saved(source.clone(), "dead", LOCAL);
    let (_, short) = saved(source, "short", 1);

    assert_eq!(report.not_cleaned, [LOCAL, 1]);
    assert_eq!(local, dead[..common::HEADER]);
    assert_eq!(short, b"by xxxxxxxxx");
}

#[test]
fn the_names_of_this_pc_are_masked_even_in_a_memory_not_understood() {
    let mut memory = pc("[OFFICE-PC] System", 1.0);
    put_u32(&mut memory, 36, 8);
    let source = FakeSource::new().with_private_name("OFFICE-PC");
    source.set(LOCAL, memory.clone());

    let (_, header) = saved(source.clone(), "broken-header", LOCAL);
    let (report, bytes) = saved_with(source, "broken", LOCAL, Uncleaned::Keep);

    assert_eq!(header, memory[..common::HEADER]);
    assert_eq!(report.not_cleaned, [LOCAL]);
    assert!(!holds(&bytes, "OFFICE-PC"));
    assert_eq!(bytes.len(), memory.len());
    assert_eq!(bytes[..common::HEADER], memory[..common::HEADER]);
}
