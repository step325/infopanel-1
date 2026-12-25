//! The manifest of the Windows executable: administrator, as the original asks
//! (`Resources/app.manifest:10`), which LibreHardwareMonitor needs to read the hardware.
//! The DPI awareness is set by the program itself.
//!
//! And where Windows looks for the libraries it imports: beside it and in `System32`
//! alone. They are loaded before the first instruction, with the `PATH` the user chose,
//! and those of Visual C++ are not part of Windows: without this, a missing one would be
//! taken from a folder of the user and run with the rights of an administrator.
//!
//! And the icon of the original in the program file, compiled with `llvm-rc` (or what
//! `LLVM_RC` names); without it the program is built all the same, with no icon.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The `.res` of the icon of the original, made in the folder of the build; else why not.
fn icon_resource() -> Result<PathBuf, String> {
    let of_cargo = |name: &str| std::env::var_os(name).ok_or(format!("{name} is not set"));
    let package = PathBuf::from(of_cargo("CARGO_MANIFEST_DIR")?);
    let out = PathBuf::from(of_cargo("OUT_DIR")?);
    let icon = package.join("../../InfoPanel/Resources/Images/favicon.ico");
    let rc = std::env::var_os("LLVM_RC").unwrap_or_else(|| "llvm-rc".into());
    compile(&rc, &icon, &out)
}

fn compile(rc: &std::ffi::OsStr, icon: &Path, out: &Path) -> Result<PathBuf, String> {
    let (script, resource) = (out.join("icon.rc"), out.join("icon.res"));
    // In the string of a script `\` escapes; Windows takes `/` as well.
    let path = icon.display().to_string().replace('\\', "/");
    std::fs::write(&script, format!("1 ICON \"{path}\"\n")).map_err(|e| e.to_string())?;
    // After `--`, a path that starts with `/` is not read as an option.
    let ended = Command::new(rc)
        .args(["/no-preprocess", "/FO"])
        .arg(&resource)
        .arg("--")
        .arg(&script)
        .status()
        .map_err(|error| format!("{}: {error}", rc.display()))?;
    match ended.success() {
        true => Ok(resource),
        false => Err(format!("{}: {ended}", rc.display())),
    }
}

/// What cargo is told about the icon; `out` is the folder of the build.
pub fn icon_lines(icon: Result<PathBuf, String>, out: &Path) -> Vec<String> {
    match icon {
        Ok(resource) => vec![format!("cargo:rustc-link-arg-bins={}", resource.display())],
        // A file that is never made: without it cargo would keep the program with no
        // icon after `llvm-rc` has been installed, as nothing it watches changes.
        Err(why) => vec![
            format!("cargo:warning=no icon in the program file: {why}"),
            format!(
                "cargo:rerun-if-changed={}",
                out.join("no-icon-yet").display()
            ),
        ],
    }
}

fn main() {
    let mut cargo = std::io::stdout();
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc");
    let asked = [
        "/MANIFEST:EMBED",
        "/MANIFESTUAC:level='requireAdministrator' uiAccess='false'",
        // `LOAD_LIBRARY_SEARCH_APPLICATION_DIR` and `LOAD_LIBRARY_SEARCH_SYSTEM32`.
        "/DEPENDENTLOADFLAG:0xA00",
    ];
    let mut lines = vec![
        "cargo:rerun-if-changed=build.rs".to_owned(),
        "cargo:rerun-if-changed=../../InfoPanel/Resources/Images/favicon.ico".to_owned(),
        "cargo:rerun-if-env-changed=LLVM_RC".to_owned(),
    ];
    if msvc {
        lines.extend(asked.map(|flag| format!("cargo:rustc-link-arg-bins={flag}")));
        let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap_or_default());
        lines.extend(icon_lines(icon_resource(), &out));
    }
    // Cargo reads what a build script prints; a failure to print stops the build.
    for line in lines {
        if writeln!(cargo, "{line}").is_err() {
            std::process::exit(1);
        }
    }
}
