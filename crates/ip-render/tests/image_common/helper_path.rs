//! Where cargo leaves the SVG helper, next to the folder of the test binaries.

use std::path::PathBuf;

pub fn svg_reader() -> PathBuf {
    let name = format!("infopanel-svg{}", std::env::consts::EXE_SUFFIX);
    let test = std::env::current_exe().ok();
    let folder = test.as_deref().and_then(|test| test.parent()?.parent());
    let program = folder.map(|folder| folder.join(name));
    let program = program.filter(|program| program.is_file());
    assert!(
        program.is_some(),
        "no SVG helper: build it first: cargo build -p ip-svg"
    );
    program.unwrap_or_default()
}
