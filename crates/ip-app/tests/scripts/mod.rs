//! The scripts of `packaging/windows`, run with the Python of the system.

#![allow(dead_code)]

use std::process::{Command, Output};

use super::documents::root;

pub const HOME: &str = "/home/builder-of-the-test";

pub fn python(arguments: &[&str]) -> Command {
    let mut command = Command::new("python3");
    command.args(["-I", "-B"]).args(arguments);
    command.env("HOME", HOME).env_remove("CARGO_HOME");
    command.env_remove("WITHOUT_VCREDIST");
    command
}

pub fn script(name: &str) -> String {
    let path = root().join("packaging/windows").join(name);
    path.to_str().unwrap_or_default().to_owned()
}

pub fn said(output: &Output) -> String {
    let both = [output.stdout.as_slice(), output.stderr.as_slice()].concat();
    String::from_utf8_lossy(&both).into_owned()
}

/// Runs `code` with the module `name` of the scripts imported.
pub fn with_module(name: &str, code: &str) -> Output {
    let code = format!("import sys; sys.path.append(sys.argv[1]); import {name}\n{code}");
    let mut command = python(&["-c", &code, &script("")]);
    command.output().unwrap_or_else(|error| {
        panic!("python3: {error}");
    })
}
