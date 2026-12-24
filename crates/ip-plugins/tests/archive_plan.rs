//! What an archive is and which of its entries are accepted. The names the original takes
//! are observed from `tools/oracle/plugin-files`; the refusals are our own.

#![allow(clippy::unwrap_used, clippy::panic)]

mod files_common;

use files_common::{data, observed, zip_of};
use ip_plugins::{InstallError, Limits, inspect_archive};

fn plan(entries: &[&str], fallback: Option<&str>) -> Result<String, InstallError> {
    let entries: Vec<(&str, &str)> = entries.iter().map(|name| (*name, "x")).collect();
    inspect_archive(zip_of(&entries), fallback, Limits::default()).map(|plan| plan.folder_name)
}

#[test]
fn the_folder_the_original_picks_is_picked_for_its_good_archives() {
    // Those it takes into another folder or with a broken name are in the tests below.
    let refused_here = ["other/InfoPanel.Demo/a.dll", "../escaped.txt"];
    let mut checked = 0;
    for case in observed("zips") {
        let entries: Vec<&str> = case["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry.as_str().unwrap())
            .collect();
        if entries.is_empty() || entries.iter().any(|e| refused_here.contains(e)) {
            continue;
        }
        let stem = case["file"].as_str().unwrap().trim_end_matches(".zip");
        let ours = plan(&entries, Some(stem)).ok();
        assert_eq!(ours.as_deref(), case["peeked"].as_str(), "{entries:?}");
        checked += 1;
    }
    assert_eq!(checked, 8);
}

#[test]
fn the_archives_written_by_dotnet_are_recognized() {
    for (file, fallback) in [
        ("dotnet-structured.zip", None),
        ("dotnet-flat.zip", Some("InfoPanel.Demo")),
    ] {
        let zip = std::io::Cursor::new(data(file));
        let plan = inspect_archive(zip, fallback, Limits::default()).unwrap();
        assert_eq!(plan.folder_name, "InfoPanel.Demo", "{file}");
    }
}

#[test]
fn a_path_that_leaves_the_folder_refuses_the_whole_archive() {
    for hostile in [
        "../x",
        "InfoPanel.A/../x",
        "InfoPanel.A/../../x",
        "InfoPanel.A\\..\\x",
        "/etc/x",
        "\\\\server\\share\\x",
        "C:/x",
        "InfoPanel.A/C:x",
        "InfoPanel.A/file:stream",
        "InfoPanel.A/.. /x",
        "InfoPanel.A/trailing./x",
        "InfoPanel.A/NUL",
        "InfoPanel.A/com1.txt",
        "InfoPanel.A/a\u{1}b",
    ] {
        let result = plan(&["InfoPanel.A/InfoPanel.A.dll", hostile], None);
        assert!(
            matches!(result, Err(InstallError::UnsafePath(_))),
            "{hostile:?}: {result:?}"
        );
    }
}

#[test]
fn an_entry_beside_the_plugin_folder_is_refused() {
    for other in ["readme.txt", "InfoPanel.B/b.dll", "other/x", "InfoPanel.Ax"] {
        let result = plan(&["InfoPanel.A/InfoPanel.A.dll", other], None);
        assert!(
            matches!(result, Err(InstallError::OutsideFolder(_))),
            "{other}: {result:?}"
        );
    }
    // The original extracts this one into `other/`, and looks for it elsewhere.
    let nested = plan(&["other/InfoPanel.A/InfoPanel.A.dll"], Some("x"));
    assert!(
        matches!(nested, Err(InstallError::NotAPlugin(_))),
        "{nested:?}"
    );
}

#[test]
fn a_symbolic_link_is_refused() {
    use std::io::Cursor;
    use zip::ZipWriter;
    use zip::write::SimpleFileOptions;
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    writer
        .add_symlink("InfoPanel.A/InfoPanel.A.dll", "/etc/passwd", options)
        .unwrap();
    let zip = writer.finish().unwrap();
    let result = inspect_archive(zip, None, Limits::default());
    assert!(
        matches!(result, Err(InstallError::UnsafePath(_))),
        "{result:?}"
    );
}

#[test]
fn a_plugin_without_its_dll_is_refused_and_the_case_of_its_name_does_not_count() {
    let missing = plan(&["InfoPanel.A/other.dll"], None);
    assert!(
        matches!(missing, Err(InstallError::MissingDll(_))),
        "{missing:?}"
    );
    let obs = plan(&["InfoPanel.OBS/", "InfoPanel.OBS/InfoPanel.Obs.dll"], None);
    assert_eq!(obs.unwrap(), "InfoPanel.OBS");
}

#[test]
fn empty_broken_and_oversized_archives_are_errors() {
    let empty = plan(&[], Some("InfoPanel.A"));
    assert!(matches!(empty, Err(InstallError::Empty)), "{empty:?}");
    let broken = std::io::Cursor::new(b"not a zip".to_vec());
    let result = inspect_archive(broken, None, Limits::default());
    assert!(matches!(result, Err(InstallError::Zip(_))), "{result:?}");
    let entries = [("InfoPanel.A/InfoPanel.A.dll", "0123456789")];
    for limits in [
        Limits {
            entries: 0,
            bytes: 100,
        },
        Limits {
            entries: 10,
            bytes: 9,
        },
    ] {
        let result = inspect_archive(zip_of(&entries), None, limits);
        assert!(matches!(result, Err(InstallError::TooLarge)), "{result:?}");
    }
}
