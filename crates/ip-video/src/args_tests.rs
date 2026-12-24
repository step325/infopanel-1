//! The command line is built as separate arguments: nothing goes through a shell.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::time::Duration;

use super::{banner, playback, report, sound};
use crate::info::Header;
use crate::{Ffmpeg, Rate, Size, VideoInfo, process};

fn video(height: u32, declares_matrix: bool) -> VideoInfo {
    VideoInfo::new(Header {
        size: Size::new(height * 16 / 9, height),
        degrees: None,
        frame_rate: Rate::new(30000, 1001),
        video_seconds: None,
        file_seconds: None,
        declares_matrix,
    })
}

fn built_from(file: &str, info: VideoInfo, repetitions: u32) -> Vec<OsString> {
    playback(Path::new(file), Size::new(320, 200), &info, repetitions)
}

fn built(file: &str, repetitions: u32) -> Vec<OsString> {
    built_from(file, video(720, true), repetitions)
}

#[test]
fn a_video_without_a_matrix_is_given_the_one_of_its_height() {
    for (height, matrix) in [
        (480, "bt601"),
        (576, "bt601"),
        (578, "bt709"),
        (2160, "bt709"),
    ] {
        let args = built_from("a.mp4", video(height, false), 1);
        let filter =
            format!("fps=30000/1001,scale=320:200:flags=bilinear:in_color_matrix={matrix}");
        assert!(args.contains(&OsString::from(filter)), "{height}: {args:?}");
    }
}

#[test]
fn raw_bgra_frames_of_the_asked_size_on_the_pipe() {
    let expected = [
        "-hide_banner",
        "-loglevel",
        "error",
        "-nostdin",
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        "mov,matroska,avi",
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

/// On every line that opens the video, ahead of it: an option after it says nothing of
/// how it is read.
#[test]
fn only_videos_that_name_no_other_file_are_opened() {
    let file = Path::new("a.mp4");
    let lines = [built("a.mp4", 1), report(file), sound(file), banner(file)];
    for args in lines {
        let input = args.iter().position(|a| a == "file:a.mp4");
        for pair in [
            ["-format_whitelist", "mov,matroska,avi"],
            ["-protocol_whitelist", "file"],
        ] {
            let pair = pair.map(OsString::from);
            let at = args.windows(2).position(|w| w == pair);
            assert!(at.is_some() && at < input, "{args:?}");
        }
    }
}

/// A real HLS list, under its own name, which `playlist::target` never lets get here:
/// without the formats `ffmpeg` opens its segment.
#[test]
fn ffmpeg_does_not_open_a_list_with_these_lines() -> Result<(), Box<dyn std::error::Error>> {
    let Ok(programs) = Ffmpeg::locate() else {
        // A test cannot fail for want of a message.
        let _ = io::stderr().write_all(b"SKIPPED: ffmpeg not found\n");
        return Ok(());
    };
    let folder = std::env::temp_dir().join(format!("ip-video-args-{}", std::process::id()));
    fs::create_dir_all(&folder)?;
    let limit = Duration::from_secs(20);
    let run = |program: &Path, args: &[&str]| {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        process::run(program, &args, limit)
    };
    let segment = folder.join("seg.ts").display().to_string();
    let source = "testsrc=size=64x48:rate=10:duration=1";
    let make = [
        "-v",
        "error",
        "-f",
        "lavfi",
        "-i",
        source,
        "-c:v",
        "mpeg2video",
    ];
    run(programs.program(), &[make.as_slice(), &[&segment]].concat())?;
    let list = folder.join("list.m3u8");
    let text = "#EXTM3U\n#EXT-X-TARGETDURATION:1\n#EXTINF:1.0,\nseg.ts\n#EXT-X-ENDLIST\n";
    fs::write(&list, text)?;

    let play = playback(&list, Size::new(64, 48), &video(48, true), 1);
    let mut lines = vec![
        (programs.program(), play),
        (programs.program(), banner(&list)),
    ];
    if let Some(ffprobe) = programs.ffprobe() {
        lines.extend([(ffprobe, report(&list)), (ffprobe, sound(&list))]);
    }
    for (program, args) in lines {
        let said = process::run(program, &args, limit)?.stderr;
        assert!(said.contains("Format not on whitelist"), "{args:?}: {said}");
    }
    // The list is a good one: with no formats given, its segment is played.
    let mut open = playback(&list, Size::new(64, 48), &video(48, true), 1);
    let at = open.iter().position(|a| a == "-format_whitelist");
    open.drain(at.map_or(0..0, |at| at..at + 2));
    let out = process::run(programs.program(), &open, limit)?;
    assert!(out.success && !out.stdout.is_empty(), "{}", out.stderr);
    fs::remove_dir_all(&folder)?;
    Ok(())
}
