//! What `build.sh` asks of the computer before the long work. It is stopped at its first
//! step by a made-up `python3`: nothing is compiled or downloaded.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

mod common;
mod documents;
mod scripts;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Output};

use common::Scratch;
use scripts::{said, script};

/// Runs `build.sh` with no `llvm-rc` where it looks for it.
fn build(scratch: &Scratch, without_icon: bool) -> Output {
    let tools = scratch.path().join("tools");
    fs::create_dir_all(&tools).unwrap();
    for name in ["python3", "cargo"] {
        let fake = tools.join(name);
        fs::write(&fake, "#!/bin/sh\necho made-up step >&2\nexit 7\n").unwrap();
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = std::env::var("PATH").unwrap();
    let mut command = Command::new("bash");
    command
        .arg(script("build.sh"))
        .arg(scratch.path().join("out"));
    command.env("PATH", format!("{}:{path}", tools.display()));
    command.env("LLVM_RC", "/nowhere/llvm-rc");
    command
        .env_remove("WITHOUT_VCREDIST")
        .env_remove("WITHOUT_ICON");
    if without_icon {
        command.env("WITHOUT_ICON", "1");
    }
    command.output().unwrap()
}

#[test]
fn without_the_compiler_of_the_icon_the_package_is_not_built() {
    let scratch = Scratch::new();
    let output = build(&scratch, false);
    assert!(!output.status.success());
    let text = said(&output);
    assert!(
        text.contains("llvm-rc") && text.contains("WITHOUT_ICON=1"),
        "{text}"
    );
    assert!(!text.contains("made-up step"), "{text}");
    assert!(!scratch.path().join("out").exists(), "something was made");
}

#[test]
fn on_purpose_the_package_is_built_without_the_icon() {
    let scratch = Scratch::new();
    let text = said(&build(&scratch, true));
    assert!(text.contains("made-up step"), "{text}");
    assert!(text.contains("NOTE") && text.contains("icon"), "{text}");
}
