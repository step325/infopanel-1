//! The manifest of the Windows executable: administrator, as the original asks
//! (`Resources/app.manifest:10`), which LibreHardwareMonitor needs to read the hardware.
//! The DPI awareness is set by the program itself.

use std::io::Write;

fn main() {
    let mut cargo = std::io::stdout();
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc");
    let asked = [
        "/MANIFEST:EMBED",
        "/MANIFESTUAC:level='requireAdministrator' uiAccess='false'",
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
