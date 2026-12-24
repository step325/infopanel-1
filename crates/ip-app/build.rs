//! The manifest of the Windows executable: administrator, as the original asks
//! (`Resources/app.manifest:10`), which LibreHardwareMonitor needs to read the hardware.
//! The DPI awareness is set by the program itself.
//!
//! And where Windows looks for the libraries it imports: beside it and in `System32`
//! alone. They are loaded before the first instruction, with the `PATH` the user chose,
//! and those of Visual C++ are not part of Windows: without this, a missing one would be
//! taken from a folder of the user and run with the rights of an administrator.

use std::io::Write;

fn main() {
    let mut cargo = std::io::stdout();
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc");
    let asked = [
        "/MANIFEST:EMBED",
        "/MANIFESTUAC:level='requireAdministrator' uiAccess='false'",
        // `LOAD_LIBRARY_SEARCH_APPLICATION_DIR` and `LOAD_LIBRARY_SEARCH_SYSTEM32`.
        "/DEPENDENTLOADFLAG:0xA00",
    ];
    let mut lines = vec!["cargo:rerun-if-changed=build.rs".to_owned()];
    if msvc {
        lines.extend(asked.map(|flag| format!("cargo:rustc-link-arg-bins={flag}")));
    }
    // Cargo reads what a build script prints; a failure to print stops the build.
    for line in lines {
        if writeln!(cargo, "{line}").is_err() {
            std::process::exit(1);
        }
    }
}
