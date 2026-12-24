//! The registry file, the versions and the releases of GitHub. Versions are observed from
//! `tools/oracle/plugin-files`; `data/github-releases.json` is a public answer of GitHub,
//! recorded on 24/12/2026 and shortened.

#![allow(clippy::unwrap_used)]

mod files_common;

use files_common::{data, observed};
use ip_plugins::{Category, DotNetVersion, Registry, is_update, latest_release, parse_releases};

const REGISTRY: &[u8] = include_bytes!("../../../plugins.json");

#[test]
fn the_registry_of_the_repository_is_read() {
    let registry = Registry::parse(REGISTRY).unwrap();
    assert_eq!(registry.entries().len(), 19);
    let spotify = &registry.entries()[1];
    assert_eq!(spotify.repo, "F3NN3X/InfoPanel.Spotify");
    assert_eq!(spotify.repo_name(), "InfoPanel.Spotify");
    assert_eq!(spotify.author(), "F3NN3X");
    assert_eq!(spotify.category, Category::Media);
}

#[test]
fn a_bad_entry_does_not_take_the_others_away() {
    let json = br#"{"plugins":[
        {"name":"no repository"},
        {"repo":"../..","name":"x"},
        {"repo":"a/b?x=1","name":"x"},
        {"repo":"a/b/c","name":"x"},
        {"repo":"owner/InfoPanel.A","category":"games","minVersion":"1.4.0","more":1}
    ]}"#;
    let registry = Registry::parse(json).unwrap();
    assert_eq!(registry.entries().len(), 1);
    let entry = &registry.entries()[0];
    assert_eq!(entry.name, "InfoPanel.A");
    assert_eq!(entry.category, Category::Other);
    assert_eq!(entry.min_version.as_deref(), Some("1.4.0"));
    assert!(Registry::parse(b"<html>").is_err());
}

#[test]
fn search_looks_at_names_and_descriptions_and_sorts_by_name() {
    let registry = Registry::parse(REGISTRY).unwrap();
    let names = |text: &str, category| -> Vec<String> {
        let found = registry.search(text, category);
        found.iter().map(|entry| entry.name.clone()).collect()
    };
    assert_eq!(names("SPOTIFY", None), ["Media", "Spotify"]);
    assert_eq!(
        names("spotify", Some(Category::Utilities)),
        Vec::<String>::new()
    );
    let media = names("", Some(Category::Media));
    assert_eq!(media[0], "Audio Meter");
    assert_eq!(names("", None).len(), 19);
}

#[test]
fn versions_parse_as_in_dotnet() {
    for case in observed("versions") {
        for (text, parses) in [("latest", "latestParses"), ("installed", "installedParses")] {
            let text = case[text].as_str().unwrap();
            // A leading `v` is taken off before: GitHub tags carry it.
            if !text.starts_with('v') {
                let ours = DotNetVersion::parse(text).is_some();
                assert_eq!(ours, case[parses].as_bool().unwrap(), "{text:?}");
            }
        }
    }
}

#[test]
fn updates_are_proposed_as_by_the_original_except_for_two_cases_we_correct() {
    let mut different = Vec::new();
    for case in observed("versions") {
        let latest = case["latest"].as_str().unwrap();
        let installed = case["installed"].as_str().unwrap();
        if is_update(latest, installed) != case["update"].as_bool().unwrap() {
            different.push((latest.to_owned(), installed.to_owned()));
        }
    }
    // `1.0.0` against `1.0` would be proposed for ever; a `v` hides a real update.
    let expected = [("1.0.0", "1.0"), ("v1.1", "1.0"), ("1.1", "v1.0")];
    let expected: Vec<_> = expected
        .iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect();
    assert_eq!(different, expected);
}

#[test]
fn a_recorded_answer_of_github_gives_the_releases_and_their_archives() {
    let releases = parse_releases(&data("github-releases.json")).unwrap();
    assert_eq!(releases.len(), 3);
    let latest = latest_release(&releases).unwrap();
    assert_eq!(
        (latest.tag.as_str(), latest.version.as_str()),
        ("v1.2.3", "1.2.3")
    );
    assert_eq!(latest.published_at, "2026-02-16T21:05:41Z");
    let asset = latest.asset.as_ref().unwrap();
    assert_eq!(asset.name, "InfoPanel.Spotify-v1.2.3.zip");
    assert_eq!(asset.size, 660_086);
    assert!(asset.url.starts_with("https://github.com/F3NN3X/"));
    assert_eq!(latest.changelog_items().len(), 4);
    assert_eq!(releases[1].version, "1.2.2");
}

#[test]
fn the_latest_release_is_the_first_final_one_with_an_archive() {
    let json = br#"[
      {"tag_name":"v4","draft":true,"assets":[{"name":"InfoPanel.A.zip","size":1,"browser_download_url":"u"}]},
      {"tag_name":"v3","prerelease":true,"assets":[{"name":"InfoPanel.A.zip","size":1,"browser_download_url":"u"}]},
      {"tag_name":"v2","assets":[{"name":"source.zip","size":1,"browser_download_url":"u"}]},
      {"tag_name":"v1","body":null,"name":null,"published_at":null,"assets":[
        {"name":"notes.txt","size":1,"browser_download_url":"u"},
        {"name":"InfoPanel.A-v1.ZIP","size":1,"browser_download_url":"u"}]}
    ]"#;
    let releases = parse_releases(json).unwrap();
    assert_eq!(releases.len(), 3, "a draft is not a release");
    assert_eq!(latest_release(&releases).unwrap().tag, "v1");
}
