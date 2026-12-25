//! The scripts of the Windows package run on made-up folders, on the system that builds
//! it: what the zip must hold, what it says without the Visual C++ DLLs, the licences.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod common;
mod documents;
mod scripts;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Output;

use common::Scratch;
use documents::read;
use scripts::{HOME, python, said, script};

/// A folder with every file of the list, and `llvm-readobj` saying that the programs
/// import one DLL of Visual C++.
fn package(scratch: &Scratch) -> (PathBuf, PathBuf) {
    let folder = scratch.path().join("infopanel-rs");
    let listed = read("packaging/windows/contents.txt");
    let names = listed.lines().map(str::trim);
    for name in names.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let file = folder.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "x").unwrap();
        if name.starts_with("dotnet/") {
            let config = r#"{"runtimeOptions":{"configProperties":
                {"System.StartupHookProvider.IsSupported":false}}}"#;
            fs::write(file.with_extension("runtimeconfig.json"), config).unwrap();
        }
    }
    let tools = scratch.path().join("tools");
    fs::create_dir(&tools).unwrap();
    readobj(&tools, "GROUP_ICON (ID 14)");
    (folder, tools)
}

/// A made-up `llvm-readobj`: the programs import one DLL and hold the resource `type`.
fn readobj(tools: &Path, held: &str) {
    let fake = tools.join("llvm-readobj");
    let said = format!(
        "#!/bin/sh\ncase \"$1\" in\n--coff-resources) echo '  Type: {held} [' ;;\n\
         *) echo '  Name: MSVCP140.dll' ;;\nesac\n"
    );
    fs::write(&fake, said).unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
}

fn checked(folder: &Path, tools: &Path, without: &[&str]) -> Output {
    let zip = folder.with_extension("zip");
    let mut zipping = python(&["-m", "zipfile", "-c"]);
    zipping.arg(&zip).arg("infopanel-rs");
    let zipped = zipping.current_dir(folder.parent().unwrap()).status();
    assert!(zipped.unwrap().success());
    let mut check = python(&[&script("check_package.py")]);
    let path = std::env::var("PATH").unwrap();
    check.env("PATH", format!("{}:{path}", tools.display()));
    for name in without {
        check.env(name, "1");
    }
    check.arg(folder).arg(zip).output().unwrap()
}

#[test]
fn a_dll_of_visual_cpp_that_a_program_imports_must_be_in_the_package() {
    let scratch = Scratch::new();
    let (folder, tools) = package(&scratch);
    let missing = checked(&folder, &tools, &[]);
    assert!(!missing.status.success());
    assert!(
        said(&missing).contains("msvcp140.dll"),
        "{}",
        said(&missing)
    );
    let on_purpose = checked(&folder, &tools, &["WITHOUT_VCREDIST"]);
    assert!(on_purpose.status.success(), "{}", said(&on_purpose));
    fs::write(folder.join("msvcp140.dll"), "x").unwrap();
    let whole = checked(&folder, &tools, &[]);
    assert!(whole.status.success(), "{}", said(&whole));
}

#[test]
fn a_program_with_no_icon_is_refused_unless_it_is_left_out_on_purpose() {
    let scratch = Scratch::new();
    let (folder, tools) = package(&scratch);
    readobj(&tools, "MANIFEST (ID 24)");
    let without = ["WITHOUT_VCREDIST"];
    let refused = checked(&folder, &tools, &without);
    assert!(!refused.status.success());
    assert!(said(&refused).contains("has no icon"), "{}", said(&refused));
    let on_purpose = checked(&folder, &tools, &["WITHOUT_VCREDIST", "WITHOUT_ICON"]);
    assert!(on_purpose.status.success(), "{}", said(&on_purpose));
}

#[test]
fn a_program_that_holds_a_folder_of_who_built_it_is_refused() {
    let scratch = Scratch::new();
    let (folder, tools) = package(&scratch);
    let path = format!("at {HOME}/.cargo/registry/src/context.rs");
    fs::write(folder.join("infopanel-svg.exe"), path).unwrap();
    let output = checked(&folder, &tools, &["WITHOUT_VCREDIST"]);
    assert!(!output.status.success());
    assert!(
        said(&output).contains("infopanel-svg.exe"),
        "{}",
        said(&output)
    );
}

#[test]
fn the_readme_without_the_dlls_does_not_say_they_are_there() {
    let scratch = Scratch::new();
    let readme = script("LEGGIMI.txt");
    for without in [false, true] {
        let written = scratch.path().join(format!("{without}.txt"));
        let mut command = python(&[&script("readme.py"), &readme]);
        command.arg(&written).arg("Versione 1 (commit abc).");
        if without {
            command.arg("--without-vcredist");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", said(&output));
        let text = fs::read_to_string(written).unwrap();
        assert!(text.ends_with("\r\nVersione 1 (commit abc).\r\n"));
        assert_eq!(text.matches('\n').count(), text.matches("\r\n").count());
        assert_eq!(text.contains("Niente da installare"), !without);
        assert_eq!(text.contains("DLL di Visual C++ NON ci sono"), without);
        assert!(text.contains("https://aka.ms/vs/17/release/vc_redist.x64.exe"));
        assert!(text.contains("\r\nAVVIARE\r\n"));
    }
}
