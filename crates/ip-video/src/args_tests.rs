//! The command line is built as separate arguments: nothing goes through a shell.

use std::ffi::OsString;
use std::path::Path;

use super::playback;
use crate::{Rate, Size};

fn built(file: &str, repetitions: u32) -> Vec<OsString> {
    let rate = Rate::new(30000, 1001).unwrap_or(Rate::DEFAULT);
    playback(Path::new(file), Size::new(320, 200), rate, repetitions)
}

#[test]
fn raw_bgra_frames_of_the_asked_size_on_the_pipe() {
    let expected = [
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-protocol_whitelist",
        "file,crypto,data",
        "-threads",
        "4",
        "-i",
        "file:/v/clip.mp4",
        "-map",
        "0:V:0",
        "-an",
        "-sn",
        "-dn",
        "-filter_threads",
        "1",
        "-vf",
        "fps=30000/1001,scale=320:200:flags=bilinear",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "bgra",
        "pipe:1",
    ];
    assert_eq!(built("/v/clip.mp4", 1), expected.map(OsString::from));
}

#[test]
fn a_short_video_is_repeated_inside_one_process() {
    let args = built("a.mp4", 4);
    let at = args.iter().position(|a| a == "-stream_loop");
    assert_eq!(
        at.and_then(|at| args.get(at + 1)),
        Some(&OsString::from("3"))
    );
    assert!(at < args.iter().position(|a| a == "-i"));
}

#[test]
fn the_path_is_one_argument_and_never_an_option_or_a_protocol() {
    for hostile in [
        r#"a "b"; rm -rf $(x) & .mp4"#,
        "-filter_complex.mp4",
        "concat:/etc/passwd",
        "http://host/x.mp4",
        r"C:\Videos\a b.mp4",
    ] {
        let args = built(hostile, 1);
        let after_input = args.iter().position(|a| a == "-i").map(|at| at + 1);
        let input = after_input.and_then(|at| args.get(at));
        assert_eq!(input, Some(&OsString::from(format!("file:{hostile}"))));
    }
}
