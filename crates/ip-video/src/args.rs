//! The command lines. Every value is an argument of its own: nothing goes through a shell.

use std::ffi::OsString;
use std::path::Path;

use crate::{Size, VideoInfo};

/// A video, or a playlist inside one, may only open what is on this computer.
const PROTOCOLS: &str = "file,crypto,data";

/// The path as an input of FFmpeg: `file:` keeps a name such as `concat:x` or `-x` from
/// being read as a protocol or an option.
fn input(file: &Path) -> OsString {
    let mut input = OsString::from("file:");
    input.push(file);
    input
}

fn words(words: &[&str]) -> impl Iterator<Item = OsString> {
    words.iter().map(OsString::from)
}

/// Raw BGRA frames of `size` at the rate of the video on the standard output, the video
/// played `repetitions` times.
pub(crate) fn playback(
    file: &Path,
    size: Size,
    info: &VideoInfo,
    repetitions: u32,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = words(&["-hide_banner", "-loglevel", "error", "-nostdin"])
        .chain(words(&["-protocol_whitelist", PROTOCOLS]))
        .collect();
    if repetitions > 1 {
        args.extend(words(&["-stream_loop"]));
        args.push((repetitions - 1).to_string().into());
    }
    // Four decoder threads and one scaler thread: more only costs memory at this pace.
    args.extend(words(&["-threads", "4", "-i"]));
    args.push(input(file));
    args.extend(words(&["-map", "0:V:0", "-an", "-sn", "-dn"]));
    args.extend(words(&["-filter_threads", "1", "-vf"]));
    // The scale is always there: it fixes the bytes of a frame, whatever the file holds.
    let Size { width, height } = size;
    let rate = info.frame_rate;
    let mut filter = format!("fps={rate},scale={width}:{height}:flags=bilinear");
    if let Some(matrix) = info.assumed_matrix {
        filter.push_str(":in_color_matrix=");
        filter.push_str(matrix.name());
    }
    args.push(filter.into());
    args.extend(words(&["-f", "rawvideo", "-pix_fmt", "bgra", "pipe:1"]));
    args
}

/// The list of the encoders of an `ffmpeg`.
pub(crate) fn encoders() -> Vec<OsString> {
    words(&["-hide_banner", "-encoders"]).collect()
}

/// What `ffprobe` is asked.
pub(crate) fn report(file: &Path) -> Vec<OsString> {
    let entries = "stream=width,height,color_space,avg_frame_rate,r_frame_rate,duration\
                   :stream_tags=DURATION:stream_side_data=rotation:format=duration";
    query("V:0", entries, file)
}

/// The question whether there is a stream of sound.
pub(crate) fn sound(file: &Path) -> Vec<OsString> {
    query("a:0", "stream=index", file)
}

fn query(stream: &str, entries: &str, file: &Path) -> Vec<OsString> {
    words(&["-v", "error", "-protocol_whitelist", PROTOCOLS])
        .chain(words(&[
            "-select_streams",
            stream,
            "-show_entries",
            entries,
        ]))
        .chain(words(&["-of", "default"]))
        .chain([input(file)])
        .collect()
}

/// What `ffmpeg` is asked when there is no `ffprobe`: it describes the input and stops.
pub(crate) fn banner(file: &Path) -> Vec<OsString> {
    words(&[
        "-hide_banner",
        "-nostdin",
        "-protocol_whitelist",
        PROTOCOLS,
        "-i",
    ])
    .chain([input(file)])
    .collect()
}

#[cfg(test)]
#[path = "args_tests.rs"]
mod tests;
