//! Shell scripts in the place of the SVG helper, to make it slow or make it fail.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub fn folder() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}

/// A helper of the name `name` that runs `body` with the request in `$kind`, `$width`
/// and `$height`, the file on its input and `$MARK` to leave traces in. `paint` answers
/// a box of one color (blue, green, red and alpha as `printf` writes them), `measured`
/// a measure of 1 by 1. The second path is that of `$RUNS`, gone at the start as `$MARK`.
pub fn helper(name: &str, body: &str) -> (PathBuf, PathBuf) {
    let runs = folder().join(format!("{name}.runs"));
    let mark = folder().join(format!("{name}.mark"));
    let _ = fs::remove_file(&runs);
    for suffix in ["", ".1", ".2", ".red", ".green"] {
        let _ = fs::remove_file(folder().join(format!("{name}.mark{suffix}")));
    }
    let script = format!(
        "#!/bin/sh\nRUNS='{}'\nMARK='{}'\nread -r kind width height\n\
         paint() {{\nprintf \"ok 1 1 $width $height 0 0 0 0\\n\"\ni=0\n\
         while [ $i -lt $((width * height)) ]; do printf \"$1\"; i=$((i + 1)); done\n}}\n\
         measured() {{\nprintf 'ok 1 1 0 0 0 0 0 0\\n'\n}}\n\
         {body}\n",
        runs.display(),
        mark.display()
    );
    let program = folder().join(name);
    fs::write(&program, script).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    (program, runs)
}
