use std::fs;

use super::LICENSES;

/// The list is made of the real dependencies: a new one has to be added to it.
#[test]
fn every_library_of_the_workspace_has_its_license_listed() {
    let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml");
    let manifest = fs::read_to_string(manifest).unwrap();
    let (_, rest) = manifest.split_once("[workspace.dependencies]").unwrap();
    let declared = rest.split("\n[").next().unwrap();
    let libraries = declared
        .lines()
        .filter(|line| !line.starts_with('#') && !line.contains("path ="))
        .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim()))
        // Used by the tests alone, not shipped.
        .filter(|name| *name != "egui_kittest");
    let mut count = 0;
    for library in libraries {
        let listed = LICENSES.iter().any(|entry| entry.name == library);
        assert!(listed, "{library} has no license listed");
        count += 1;
    }
    assert!(count > 20, "the manifest was read");
}
