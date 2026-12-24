//! The texts below were printed by the `ffprobe` of FFmpeg 9.1 on videos made by its
//! own `ffmpeg` (observed), except where a test says it is made up.

use std::time::Duration;

use super::{in_doubt, parse};
use crate::info::Matrix;
use crate::{Rate, Size};

const PLAIN: &str = "[STREAM]\nwidth=64\nheight=48\nr_frame_rate=10/1\navg_frame_rate=10/1\n\
duration=1.000000\n[/STREAM]\n[FORMAT]\nduration=1.000000\n[/FORMAT]\n";

#[test]
fn size_rate_and_duration() {
    let info = parse(PLAIN);
    assert_eq!(info.map(|i| i.size), Some(Size::new(64, 48)));
    assert_eq!(info.map(|i| i.frame_rate), Rate::new(10, 1));
    assert_eq!(info.and_then(|i| i.duration), Some(Duration::from_secs(1)));
}

#[test]
fn a_quarter_turn_swaps_the_size() {
    let rotated = PLAIN.replace(
        "[/STREAM]",
        "[SIDE_DATA]\nrotation=90\n[/SIDE_DATA]\n[/STREAM]",
    );
    for text in [rotated.clone(), rotated.replace("=90", "=-90")] {
        assert_eq!(parse(&text).map(|i| i.size), Some(Size::new(48, 64)));
    }
    let upside_down = rotated.replace("=90", "=180");
    assert_eq!(parse(&upside_down).map(|i| i.size), Some(Size::new(64, 48)));
}

#[test]
fn a_stream_without_a_duration_takes_the_one_of_the_file() {
    let mkv = "[STREAM]\nwidth=64\nheight=48\nr_frame_rate=30000/1001\n\
avg_frame_rate=30000/1001\nduration=N/A\n[/STREAM]\n[FORMAT]\nduration=2.023000\n[/FORMAT]\n";
    let info = parse(mkv);
    assert_eq!(info.map(|i| i.frame_rate), Rate::new(30000, 1001));
    assert_eq!(
        info.and_then(|i| i.duration),
        Some(Duration::from_millis(2023))
    );
    assert_eq!(info.and_then(|i| i.video_length), None);
    let plain = parse(PLAIN).and_then(|i| i.video_length);
    assert_eq!(plain, Some(Duration::from_secs(1)));
}

#[test]
fn a_video_that_names_its_matrix_keeps_it() {
    let tagged = |matrix: &str| {
        let line = format!("height=48\ncolor_space={matrix}");
        parse(&PLAIN.replace("height=48", &line)).map(|i| i.assumed_matrix)
    };
    for matrix in ["bt709", "bt470bg", "bt2020nc", "bt2020c", "gbr"] {
        assert_eq!(tagged(matrix), Some(None), "{matrix}");
    }
    assert_eq!(tagged("unknown"), Some(Some(Matrix::Bt601)));
    // A video stored upright: the rule reads the height as stored.
    let tall = PLAIN.replace("height=48", "height=1080\nrotation=90");
    assert_eq!(
        parse(&tall).and_then(|i| i.assumed_matrix),
        Some(Matrix::Bt709)
    );
}

/// The player of the original reads bt709, bt470bg, bt2020nc and bt2020c from a file
/// (`tools/oracle/video-player`): for any other label it goes by the height.
#[test]
fn a_matrix_the_original_does_not_read_is_chosen_by_the_height() {
    for label in ["smpte170m", "smpte240m", "fcc", "ycgco"] {
        for (height, matrix) in [(480, Matrix::Bt601), (720, Matrix::Bt709)] {
            let lines = format!("height={height}\ncolor_space={label}");
            let info = parse(&PLAIN.replace("height=48", &lines));
            let assumed = info.and_then(|i| i.assumed_matrix);
            assert_eq!(assumed, Some(matrix), "{label} {height}");
        }
    }
}

#[test]
fn a_file_with_no_video_stream() {
    assert_eq!(parse("[FORMAT]\nduration=1.000000\n[/FORMAT]\n"), None);
}

/// Made up: what a broken or odd header could say.
#[test]
fn rates_that_make_no_sense_fall_back() {
    let none = PLAIN.replace("=10/1", "=0/0").replace("=1.000000", "=N/A");
    assert_eq!(parse(&none).map(|i| i.frame_rate), Some(Rate::DEFAULT));
    assert_eq!(parse(&none).and_then(|i| i.duration), None);
    let average_missing = PLAIN.replace("avg_frame_rate=10/1", "avg_frame_rate=0/0");
    assert_eq!(
        parse(&average_missing).map(|i| i.frame_rate),
        Rate::new(10, 1)
    );
    let time_base = PLAIN.replace("=10/1", "=90000/1");
    assert_eq!(parse(&time_base).map(|i| i.frame_rate), Some(Rate::DEFAULT));
}

/// Printed for an MKV of 3 frames with 0.45 seconds of sound.
const SHORT_MKV: &str = "[STREAM]\nwidth=64\nheight=48\nr_frame_rate=25/1\n\
avg_frame_rate=25/1\nduration=0.458000\nTAG:DURATION=00:00:00.120000000\n[/STREAM]\n\
[FORMAT]\nduration=0.458000\n[/FORMAT]\n";

#[test]
fn a_stream_as_long_as_the_file_goes_by_its_tag() {
    let info = parse(SHORT_MKV);
    let length = Some(Duration::from_millis(120));
    assert_eq!(info.and_then(|i| i.video_length), length);
    assert!(!in_doubt(SHORT_MKV));
}

/// Without the tag only the sound can tell whether the length is the one of the video.
#[test]
fn a_stream_as_long_as_the_file_with_no_tag_is_in_doubt() {
    let untagged = SHORT_MKV.replace("TAG:DURATION=00:00:00.120000000\n", "");
    assert!(in_doubt(&untagged));
    assert!(!in_doubt(
        &untagged.replace("=0.458000\n[/STREAM]", "=0.120000\n[/STREAM]")
    ));
    assert!(!in_doubt(&PLAIN.replace("=1.000000", "=N/A")));
}
