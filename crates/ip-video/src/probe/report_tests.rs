//! The texts below were printed by the `ffprobe` of FFmpeg 9.1 on videos made by its
//! own `ffmpeg` (observed), except where a test says it is made up.

use std::time::Duration;

use super::parse;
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
