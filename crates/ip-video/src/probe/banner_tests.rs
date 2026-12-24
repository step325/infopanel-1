//! What `ffmpeg -i` writes. The first texts were observed: FFmpeg 9.1 on Linux, and the
//! Windows `ffmpeg.exe` of the original program (FFmpeg 8, run with Wine), which spells
//! the rotation `displaymatrix`.

use std::time::Duration;

use super::{Banner, parse};
use crate::info::Matrix;
use crate::{Rate, Size, VideoInfo};

const PLAIN: &str = "Input #0, mov,mp4,m4a,3gp,3g2,mj2, from 'plain.mp4':\n\
  Duration: 00:00:01.00, start: 0.000000, bitrate: 37 kb/s\n\
  Stream #0:0[0x1](und): Video: mpeg4 (Simple Profile) (mp4v / 0x7634706D), yuv420p, \
64x48 [SAR 1:1 DAR 4:3], 29 kb/s, 10 fps, 10 tbr, 10240 tbn (default)\n\
At least one output file must be specified\n";

fn video(text: &str) -> Option<VideoInfo> {
    match parse(text) {
        Banner::Video(info) => Some(info),
        Banner::NoVideo | Banner::Unreadable => None,
    }
}

#[test]
fn size_rate_and_duration() {
    let info = video(PLAIN);
    assert_eq!(info.map(|i| i.size), Some(Size::new(64, 48)));
    assert_eq!(info.map(|i| i.frame_rate), Rate::new(10, 1));
    assert_eq!(info.and_then(|i| i.duration), Some(Duration::from_secs(1)));
}

#[test]
fn both_spellings_of_a_rotation() {
    for line in [
        "      Display Matrix: rotation of 90.00 degrees",
        "      displaymatrix: rotation of -90.00 degrees",
    ] {
        let text = PLAIN.replace("At least", &format!("    Side data:\n{line}\nAt least"));
        assert_eq!(
            video(&text).map(|i| i.size),
            Some(Size::new(48, 64)),
            "{line}"
        );
    }
}

#[test]
fn a_rate_printed_with_decimals_is_the_ntsc_fraction() {
    let mkv = "Input #0, matroska,webm, from 'ntsc.mkv':\n\
  Duration: 00:00:02.02, start: -0.023000, bitrate: 139 kb/s\n\
  Stream #0:0: Video: mpeg4 (Simple Profile), yuv420p(tv, progressive), \
64x48 [SAR 1:1 DAR 4:3], 29.97 fps, 29.97 tbr, 1k tbn\n\
  Stream #0:1: Audio: aac (LC), 44100 Hz, mono, fltp\n";
    let info = video(mkv);
    assert_eq!(info.map(|i| i.frame_rate), Rate::new(30000, 1001));
    assert_eq!(
        info.and_then(|i| i.duration),
        Some(Duration::from_millis(2020))
    );
}

#[test]
fn sound_alone_is_not_a_video() {
    let audio = "Input #0, mov,mp4,m4a,3gp,3g2,mj2, from 'audio.m4a':\n\
  Duration: 00:00:01.00, start: 0.000000, bitrate: 77 kb/s\n\
  Stream #0:0[0x1](und): Audio: aac (LC) (mp4a / 0x6134706D), 44100 Hz, mono, fltp\n";
    assert_eq!(parse(audio), Banner::NoVideo);
}

#[test]
fn an_error_is_not_a_banner() {
    let error = "x.mp4: Invalid data found when processing input\n";
    assert_eq!(parse(error), Banner::Unreadable);
}

/// The formats of the first three lines were observed, the others are made up.
#[test]
fn a_video_that_names_its_matrix_keeps_it() {
    let assumed = |format: &str| {
        let text = PLAIN.replace("yuv420p,", &format!("{format},"));
        video(&text).map(|i| i.assumed_matrix)
    };
    for format in [
        "yuv420p(tv, bt709/unknown/unknown, progressive)",
        "rgb24(pc, gbr/unknown/unknown, progressive)",
        "yuv420p(tv, progressive)",
        "yuv420p(tv, bt709)",
        "yuv420p10le(tv, bt2020nc/bt2020/smpte2084)",
    ] {
        let named = format.contains("bt") || format.contains("gbr");
        let expected = (!named).then_some(Matrix::Bt601);
        assert_eq!(assumed(format), Some(expected), "{format}");
    }
    let primaries_alone = "yuv420p(tv, unknown/bt709/unknown)";
    assert_eq!(assumed(primaries_alone), Some(Some(Matrix::Bt601)));
    // Not one of the labels the original reads: the height decides.
    let not_read = "yuv420p(tv, smpte170m/bt709/bt709)";
    assert_eq!(assumed(not_read), Some(Some(Matrix::Bt601)));
}

/// Made up: a cover picture beside the video, a tag with digits around an `x`, and a
/// duration and a rate that are missing.
#[test]
fn the_cover_is_skipped_and_missing_values_fall_back() {
    let text = "Input #0, mov, from 'a.mp4':\n  Duration: N/A, bitrate: N/A\n\
  Stream #0:0: Video: mjpeg, yuvj420p, 600x600, 90k tbr, 90k tbn (attached pic)\n\
  Stream #0:1: Video: h264 (avc1 / 0x31637661), yuv420p, 1280x720, 1k tbr, 1k tbn\n";
    let info = video(text);
    assert_eq!(info.map(|i| i.size), Some(Size::new(1280, 720)));
    assert_eq!(info.map(|i| i.frame_rate), Some(Rate::DEFAULT));
    assert_eq!(info.and_then(|i| i.duration), None);
}
