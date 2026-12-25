//! What `build.rs` tells cargo about the icon of the program file.

#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
#[path = "../build.rs"]
mod build;

use std::path::Path;

/// Cargo runs a build script again while a file it watches is not there: after a failure
/// the icon is tried at every build, whatever has changed on the computer since.
#[test]
fn a_build_with_no_icon_is_asked_again_at_the_next_one() {
    let out = Path::new("/nowhere/out");
    let lines = build::icon_lines(Err("no llvm-rc".to_owned()), out);
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("cargo:warning=no icon"))
    );
    let watched = lines
        .iter()
        .find_map(|line| line.strip_prefix("cargo:rerun-if-changed="));
    assert!(
        watched.is_some_and(|file| Path::new(file).starts_with(out)),
        "{lines:?}"
    );
    let resource = out.join("icon.res");
    let asked = format!("cargo:rustc-link-arg-bins={}", resource.display());
    assert_eq!(build::icon_lines(Ok(resource), out), [asked]);
}
