//! The file of third-party licences of the Windows package, as `licenses.py` writes it.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod documents;
mod scripts;

use documents::read;
use scripts::{said, with_module};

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
