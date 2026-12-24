use super::Measure;
use crate::info::Header;
use crate::{Rate, Size, VideoInfo};

/// Ten frames a second, in a file of `seconds`.
fn file_of(seconds: Option<f64>) -> VideoInfo {
    VideoInfo::new(Header {
        size: Size::new(64, 48),
        degrees: None,
        frame_rate: Rate::new(10, 1),
        video_seconds: None,
        file_seconds: seconds,
        declares_matrix: true,
    })
}

fn counted(info: &VideoInfo, passes: &[(u64, u32)]) -> Option<u64> {
    let mut measure = Measure::default();
    for &(frames, repetitions) in passes {
        measure.count(info, frames, repetitions, true);
    }
    measure.length()
}

#[test]
fn a_count_as_long_as_the_file_is_believed_at_once() {
    let info = file_of(Some(1.0));
    assert_eq!(counted(&info, &[(10, 1)]), Some(10));
    assert_eq!(counted(&info, &[(9, 1)]), Some(9));
    assert_eq!(counted(&file_of(None), &[(4, 1)]), Some(4));
}

#[test]
fn a_count_short_of_the_file_is_believed_the_second_time() {
    // As with a sound longer than the video.
    let info = file_of(Some(1.6));
    assert_eq!(counted(&info, &[(10, 1)]), None);
    assert_eq!(counted(&info, &[(10, 1), (10, 1)]), Some(10));
    assert_eq!(counted(&info, &[(4, 1), (10, 1)]), None);
}

#[test]
fn a_later_pass_that_says_otherwise_takes_the_count_back() {
    let info = file_of(Some(7.5));
    assert_eq!(counted(&info, &[(75, 1), (4, 1)]), None);
    assert_eq!(counted(&info, &[(75, 1), (4, 1), (75, 1)]), Some(75));
}

#[test]
fn a_pass_of_several_plays_checks_the_count() {
    let info = file_of(Some(1.0));
    // A frame more at each seam is as expected.
    assert_eq!(counted(&info, &[(10, 1), (20, 2)]), Some(10));
    assert_eq!(counted(&info, &[(10, 1), (22, 2)]), Some(10));
    assert_eq!(counted(&info, &[(20, 2)]), None);
    // Four frames were counted of a video that plays 75.
    assert_eq!(counted(&file_of(None), &[(4, 1), (975, 13)]), None);
}

/// Errors written by a pass that ended well: a damaged file, or a read that broke.
#[test]
fn a_count_of_a_pass_with_errors_is_believed_the_second_time() {
    let info = file_of(Some(1.0));
    let mut measure = Measure::default();
    measure.count(&info, 10, 1, false);
    assert_eq!(measure.length(), None);
    measure.count(&info, 10, 1, false);
    assert_eq!(measure.length(), Some(10));
}
