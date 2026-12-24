//! `PluginInfo.ini`, against what `ini-parser` 2.5.3 reads in `tools/oracle/plugin-files`.

#![allow(clippy::unwrap_used)]

mod files_common;

use files_common::observed;
use ip_plugins::PluginInfo;

fn fields(info: &PluginInfo) -> [Option<&str>; 5] {
    [
        info.name.as_deref(),
        info.description.as_deref(),
        info.author.as_deref(),
        info.version.as_deref(),
        info.website.as_deref(),
    ]
}

fn parse(text: &str) -> PluginInfo {
    PluginInfo::parse(text.as_bytes())
}

#[test]
fn what_the_original_reads_is_read_the_same() {
    for case in observed("ini") {
        let name = case["name"].as_str().unwrap();
        // Without a BOM the original reads ASCII and loses the accents: see below.
        if !case["error"].is_null() || name == "utf8-without-bom" {
            continue;
        }
        let info = parse(case["text"].as_str().unwrap());
        let expected: Vec<Option<&str>> = case["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(serde_json::Value::as_str)
            .collect();
        assert_eq!(fields(&info).to_vec(), expected, "{name}");
    }
}

#[test]
fn a_file_the_original_refuses_still_gives_what_can_be_read() {
    // The original throws `ParsingException`, and no plugin at all is found.
    let refused: Vec<_> = observed("ini")
        .into_iter()
        .filter(|case| !case["error"].is_null())
        .collect();
    assert_eq!(refused.len(), 4);
    for case in refused {
        let info = parse(case["text"].as_str().unwrap());
        assert!(info.name.is_some(), "{}", case["name"]);
    }
    assert_eq!(
        parse("[PluginInfo]\nName=first\nName=second\n")
            .name
            .as_deref(),
        Some("first")
    );
}

#[test]
fn utf8_is_read_with_or_without_the_bom() {
    let info = parse("[PluginInfo]\nName=Città\n");
    assert_eq!(info.name.as_deref(), Some("Città"));
}

#[test]
fn the_files_of_the_two_bundled_plugins_are_read() {
    let extras = PluginInfo::parse(include_bytes!("../../../InfoPanel.Extras/PluginInfo.ini"));
    assert_eq!(extras.name.as_deref(), Some("InfoPanel.Extras Superpack"));
    assert_eq!(extras.version.as_deref(), Some("1.0.0"));
    let stopwatch = PluginInfo::parse(include_bytes!(
        "../../../InfoPanel.StopWatch/PluginInfo.ini"
    ));
    assert_eq!(stopwatch.name.as_deref(), Some("InfoPanel.StopWatch"));
    assert_eq!(stopwatch.version.as_deref(), Some("1.0.2"));
    assert_eq!(stopwatch.website, None);
}
