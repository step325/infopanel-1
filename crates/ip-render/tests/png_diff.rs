//! The command line tool that compares two PNG files.

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;
use std::process::{Command, Output};

use ip_render::Pixels;

fn file(name: &str, level: u8) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let data = [level, level, level, 255].repeat(6);
    let png = Pixels::new(3, 2, data).unwrap().to_png().unwrap();
    std::fs::write(&path, png).unwrap();
    path
}

fn run(arguments: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_png-diff"))
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn it_says_how_far_apart_two_pictures_are_and_draws_where() {
    let (left, right) = (file("left.png", 10), file("right.png", 14));
    let diff = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("diff.png");
    let _ = std::fs::remove_file(&diff);
    let output = run(&[left.as_ref(), right.as_ref(), diff.as_ref()]);
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("max 4") && text.contains("6 of 6"), "{text}");
    let drawn = Pixels::from_png(&std::fs::read(diff).unwrap()).unwrap();
    assert_eq!(&drawn.data()[..4], &[0, 0, 255, 255]);

    let within = run(&[
        "--tolerance".as_ref(),
        "4".as_ref(),
        left.as_ref(),
        right.as_ref(),
    ]);
    assert_eq!(within.status.code(), Some(0));
}

#[test]
fn a_missing_file_or_argument_is_an_error() {
    let left = file("alone.png", 1);
    assert_eq!(run(&[left.as_ref()]).status.code(), Some(2));
    let output = run(&[left.as_ref(), "no-such.png".as_ref()]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
}
