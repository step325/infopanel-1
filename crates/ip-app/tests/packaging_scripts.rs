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
use scripts::{HOME, python, said, script, with_module};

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
    let fake = tools.join("llvm-readobj");
    fs::write(&fake, "#!/bin/sh\necho '  Name: MSVCP140.dll'\n").unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    (folder, tools)
}

fn checked(folder: &Path, tools: &Path, without: bool) -> Output {
    let zip = folder.with_extension("zip");
    let mut zipping = python(&["-m", "zipfile", "-c"]);
    zipping.arg(&zip).arg("infopanel-rs");
    let zipped = zipping.current_dir(folder.parent().unwrap()).status();
    assert!(zipped.unwrap().success());
    let mut check = python(&[&script("check_package.py")]);
    let path = std::env::var("PATH").unwrap();
    check.env("PATH", format!("{}:{path}", tools.display()));
    if without {
        check.env("WITHOUT_VCREDIST", "1");
    }
    check.arg(folder).arg(zip).output().unwrap()
}

#[test]
fn a_dll_of_visual_cpp_that_a_program_imports_must_be_in_the_package() {
    let scratch = Scratch::new();
    let (folder, tools) = package(&scratch);
    let missing = checked(&folder, &tools, false);
    assert!(!missing.status.success());
    assert!(
        said(&missing).contains("msvcp140.dll"),
        "{}",
        said(&missing)
    );
    let on_purpose = checked(&folder, &tools, true);
    assert!(on_purpose.status.success(), "{}", said(&on_purpose));
    fs::write(folder.join("msvcp140.dll"), "x").unwrap();
    let whole = checked(&folder, &tools, false);
    assert!(whole.status.success(), "{}", said(&whole));
}

#[test]
fn a_program_that_holds_a_folder_of_who_built_it_is_refused() {
    let scratch = Scratch::new();
    let (folder, tools) = package(&scratch);
    let path = format!("at {HOME}/.cargo/registry/src/context.rs");
    fs::write(folder.join("infopanel-svg.exe"), path).unwrap();
    let output = checked(&folder, &tools, true);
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

#[test]
fn without_the_dlls_the_licences_do_not_speak_of_them_as_shipped() {
    let output = with_module("licenses", "print('\\n'.join(licenses.head(None)))");
    let text = said(&output);
    assert!(output.status.success(), "{text}");
    assert!(
        text.contains("Not in this package") && !text.contains("These DLLs"),
        "{text}"
    );
}

/// The libraries compiled into the Skia binaries of `skia.lib`, as `llvm-nm` shows them.
#[test]
fn the_libraries_inside_skia_have_their_licences_and_the_file_must_be_there() {
    let text = read("packaging/windows/skia-licenses.txt");
    for library in [
        "Wuffs",
        "libpng",
        "libjpeg-turbo",
        "libwebp",
        "zlib",
        "Expat",
        "HarfBuzz",
        "ICU",
        "Vulkan Memory Allocator",
    ] {
        assert!(text.contains(&format!("\n### {library} ")), "{library}");
    }
    assert!(text.contains("work of the Independent JPEG Group"));
    let gone = with_module(
        "licenses",
        "licenses.skia_libraries(licenses.Path('/nowhere/at-all.txt'))",
    );
    assert!(!gone.status.success());
    assert!(said(&gone).contains("ERROR: licences"), "{}", said(&gone));
}

#[test]
fn the_licences_carry_the_text_of_the_mozilla_licence() {
    let text = read("packaging/windows/mpl-2.0.txt");
    assert!(text.starts_with("Mozilla Public License Version 2.0"));
    assert!(text.contains("Exhibit B - \"Incompatible With Secondary Licenses\""));
    let output = with_module("licenses", "print(licenses.mpl_text())");
    assert!(said(&output).contains("10.4. Distributing Source Code Form"));
    let gone = with_module(
        "licenses",
        "licenses.mpl_text(licenses.Path('/nowhere.txt'))",
    );
    assert!(said(&gone).contains("ERROR: licences"), "{}", said(&gone));
}

#[test]
fn the_licences_of_skia_are_those_of_the_version_that_is_linked() {
    let lock = read("Cargo.lock").replace('\r', "");
    let (_, after) = lock
        .split_once("name = \"skia-bindings\"\nversion = \"")
        .unwrap();
    let version = after.split('"').next().unwrap();
    let asked = |version: &str| {
        let code = format!("licenses.skia_libraries(version='{version}')");
        with_module("licenses", &code)
    };
    let same = asked(version);
    assert!(same.status.success(), "{}", said(&same));
    let other = asked("0.1.0");
    assert!(!other.status.success());
    assert!(said(&other).contains("ERROR: licences"), "{}", said(&other));
}
