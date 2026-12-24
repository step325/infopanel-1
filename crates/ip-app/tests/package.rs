//! The Windows package and the two documents that go with it, held to the code: what a
//! tester is told to type, press or find must be there, and every entry of the register
//! that only Windows can prove has a step. Nothing here builds the package: the list it
//! is checked against after the build (`packaging/windows/contents.txt`) is.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use ip_app::cli::USAGE;
use ip_plugins::{BUNDLED_FOLDER, BUNDLED_PLUGINS, HostProgram};
use ip_sensors::libre::HelperCommand;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap()
}

fn readme() -> String {
    read("packaging/windows/LEGGIMI.txt")
}

fn checklist() -> String {
    read("docs/rust-port/COLLAUDO.md")
}

/// The pieces of `text` between two `mark`s on the same line.
fn between<'a>(text: &'a str, mark: &str) -> BTreeSet<&'a str> {
    let pieces = |line: &'a str| line.split(mark).skip(1).step_by(2);
    text.lines().flat_map(pieces).collect()
}

/// The identifiers of the register that only a Windows PC can prove.
fn on_windows_only() -> Vec<String> {
    let rows = read("docs/rust-port/inventario.csv");
    let fields = rows
        .lines()
        .map(|row| row.splitn(5, ';').collect::<Vec<_>>());
    let wanted = fields.filter(|row| row.get(3) == Some(&"solo-windows"));
    wanted.map(|row| row[1].to_owned()).collect()
}

#[test]
fn every_entry_to_be_proven_on_windows_has_a_step_of_the_checklist() {
    let text = checklist();
    let words = text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-');
    let cited: BTreeSet<&str> = words.collect();
    let entries = on_windows_only();
    assert!(entries.len() > 50, "the register was not read");
    let missing: Vec<&String> = entries
        .iter()
        .filter(|id| !cited.contains(id.as_str()))
        .collect();
    assert!(missing.is_empty(), "with no step: {missing:?}");
}

#[test]
fn the_documents_name_only_options_of_the_command_line() {
    for text in [readme(), checklist()] {
        let words = text.split(|c: char| c.is_whitespace() || "`\"(),.:;".contains(c));
        for option in words.filter(|word| word.len() > 2 && word.starts_with("--")) {
            if option.trim_matches('-').is_empty() {
                continue;
            }
            assert!(USAGE.contains(&format!("  {option} ")), "{option}");
        }
    }
}

/// All the sources where the words shown on the screen are written.
fn screen_words() -> String {
    let mut all = read("crates/ip-platform/src/tray.rs");
    let mut folders = vec![root().join("crates/ip-ui/src")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                all.push_str(&fs::read_to_string(path).unwrap());
            }
        }
    }
    all
}

/// In the readme the words of the screen are between double quotes, in the checklist in
/// bold; nothing else is written that way.
#[test]
fn the_words_quoted_from_the_screen_are_those_of_the_interface() {
    let (readme, checklist, words) = (readme(), checklist(), screen_words());
    let quoted = between(&readme, "\"");
    let bold = between(&checklist, "**");
    assert!(!quoted.is_empty() && !bold.is_empty());
    let unknown: Vec<&&str> = quoted
        .iter()
        .chain(&bold)
        .filter(|label| !words.contains(&format!("\"{label}\"")))
        .collect();
    assert!(unknown.is_empty(), "not on any screen: {unknown:?}");
}

#[test]
fn the_readme_names_the_places_and_files_of_the_program() {
    let text = readme();
    for named in [
        r"%LOCALAPPDATA%\infopanel-rs",
        r"%LOCALAPPDATA%\infopanel-rs\logs",
        r"C:\ProgramData\infopanel-rs\plugins",
        r"C:\ProgramData\infopanel-rs\hosts",
        r"HKLM\SOFTWARE\infopanel-rs",
        r"C:\Program Files",
        "infopanel-rs.exe",
        "ffmpeg.exe",
        "ffprobe.exe",
        "vc_redist.x64.exe",
    ] {
        assert!(text.contains(named), "{named}");
    }
}

/// Where the program looks beside itself, as a line of the list of the package.
fn beside(app: &Path, found: &Path) -> String {
    let inside = found.strip_prefix(app).unwrap();
    let parts = inside.iter().map(|part| part.to_str().unwrap());
    parts.collect::<Vec<_>>().join("/")
}

#[test]
fn the_list_of_the_package_holds_what_the_program_looks_for_beside_itself() {
    let listed = read("packaging/windows/contents.txt");
    let listed: BTreeSet<&str> = listed
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let app = std::path::absolute("app").unwrap();
    let host = HostProgram::beside(&app, &app).unwrap();
    let helper = HelperCommand::beside(&app);
    let mut wanted = vec![
        "infopanel-rs.exe".to_owned(),
        "infopanel-svg.exe".to_owned(),
        "LEGGIMI.txt".to_owned(),
        "LICENSE".to_owned(),
        "LICENZE-TERZE-PARTI.txt".to_owned(),
        beside(&app, host.program()),
        beside(&app, helper.program()),
    ];
    for plugin in BUNDLED_PLUGINS {
        wanted.push(format!("{BUNDLED_FOLDER}/{plugin}/{plugin}.dll"));
        wanted.push(format!("{BUNDLED_FOLDER}/{plugin}/PluginInfo.ini"));
    }
    for file in wanted {
        assert!(listed.contains(file.as_str()), "{file}");
    }
}
