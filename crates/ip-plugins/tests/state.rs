//! `plugins.bin`. What .NET writes and reads is observed from `tools/oracle/plugin-files`,
//! which runs on Linux: the Windows line ends of the writer are deduced.

#![allow(clippy::unwrap_used)]

mod files_common;

use files_common::{TempDir, observed};
use ip_plugins::DisabledPlugins;

const EXTRAS: &str = r"plugins\InfoPanel.Extras\InfoPanel.Extras.dll";

fn bytes_of(hex: &str) -> Vec<u8> {
    let pair = |i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
    (0..hex.len()).step_by(2).map(pair).collect()
}

#[test]
fn a_file_of_the_original_is_written_back_byte_for_byte() {
    for case in observed("written") {
        let original = bytes_of(case["hex"].as_str().unwrap());
        let state = DisabledPlugins::parse(&original);
        let lines: Vec<&str> = state.keys().iter().map(String::as_str).collect();
        let expected: Vec<_> = case["lines"].as_array().unwrap().iter().collect();
        assert_eq!(lines, expected);
        assert_eq!(state.to_bytes(), original);
    }
}

#[test]
fn lines_are_split_as_read_all_lines_of_dotnet_does() {
    for case in observed("lines") {
        let text = case["text"].as_str().unwrap();
        let state = DisabledPlugins::parse(text.as_bytes());
        let expected: Vec<_> = case["lines"].as_array().unwrap().iter().collect();
        let lines: Vec<&str> = state.keys().iter().map(String::as_str).collect();
        assert_eq!(lines, expected, "{text:?}");
    }
}

#[test]
fn a_plugin_is_off_only_when_its_exact_line_is_there() {
    let state = DisabledPlugins::parse(format!("{EXTRAS}\r\n").as_bytes());
    assert!(!state.is_enabled(EXTRAS));
    // `List.Contains` of the original: ordinal, case included.
    assert!(state.is_enabled(&EXTRAS.to_lowercase()));
}

#[test]
fn switching_off_adds_one_line_at_the_end_and_switching_on_removes_it() {
    let mut state = DisabledPlugins::parse(b"a\r\nb\r\n");
    state.set_enabled("c", false);
    state.set_enabled("c", false);
    assert_eq!(state.to_bytes(), b"a\r\nb\r\nc\r\n");
    state.set_enabled("a", true);
    assert_eq!(state.to_bytes(), b"b\r\nc\r\n");
}

#[test]
fn a_missing_file_leaves_every_plugin_on() {
    let folder = TempDir::new();
    let state = DisabledPlugins::load(&folder.path().join("plugins.bin")).unwrap();
    assert!(state.keys().is_empty());
}

#[test]
fn saving_creates_the_folder_and_leaves_no_other_file() {
    let folder = TempDir::new();
    let file = folder.path().join("data/plugins.bin");
    let mut state = DisabledPlugins::default();
    state.set_enabled(EXTRAS, false);
    state.save(&file).unwrap();
    state.save(&file).unwrap();
    assert_eq!(folder.names("data"), ["plugins.bin"]);
    assert_eq!(DisabledPlugins::load(&file).unwrap(), state);
}

#[test]
fn a_file_that_cannot_be_read_is_an_error_and_not_an_empty_list() {
    // The original swallows it and then rewrites the file with everything on.
    let folder = TempDir::new();
    assert!(DisabledPlugins::load(folder.path()).is_err());
}
