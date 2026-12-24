//! Reading real files, with `ffprobe` and with `ffmpeg` alone.

mod common;

use std::fs;
use std::time::Duration;

use common::{TestResult, ffmpeg, make, moving, scratch};
use ip_video::{Ffmpeg, PlayerOptions, Rate, Size, VideoError, VideoPlayer};

#[test]
fn size_rate_and_duration_with_and_without_ffprobe() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let file = moving(&ffmpeg, "probe-plain", 10, 1)?;
    let turned = file.with_file_name("turned.mp4");
    let from = file.display().to_string();
    make(
        &ffmpeg,
        &turned,
        &["-display_rotation", "90", "-i", &from, "-c", "copy"],
    )?;
    let alone = Ffmpeg::new(ffmpeg.program().to_owned(), None);
    for programs in [&ffmpeg, &alone] {
        let info = programs.probe(&file)?;
        assert_eq!(info.size, Size::new(64, 48));
        assert_eq!(Some(info.frame_rate), Rate::new(10, 1));
        assert_eq!(info.duration, Some(Duration::from_secs(1)));
        assert_eq!(programs.probe(&turned)?.size, Size::new(48, 64));
    }
    Ok(())
}

#[test]
fn what_cannot_be_played_says_why() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let folder = scratch("probe-errors")?;
    let sound = folder.join("sound.m4a");
    make(&ffmpeg, &sound, &["-f", "lavfi", "-i", "sine=duration=1"])?;
    let noise = folder.join("noise.mp4");
    fs::write(&noise, [7u8; 4096])?;
    let alone = Ffmpeg::new(ffmpeg.program().to_owned(), None);
    for programs in [&ffmpeg, &alone] {
        let answer = programs.probe(&sound);
        assert!(matches!(answer, Err(VideoError::NoVideo(_))), "{answer:?}");
        let answer = programs.probe(&noise);
        assert!(
            matches!(answer, Err(VideoError::Unreadable { .. })),
            "{answer:?}"
        );
        let answer = programs.probe(&folder.join("gone.mp4"));
        assert!(
            matches!(answer, Err(VideoError::FileNotFound(_))),
            "{answer:?}"
        );
    }
    let gone = Ffmpeg::new(folder.join("no-such-program"), None);
    let answer = gone.probe(&noise);
    assert!(matches!(answer, Err(VideoError::Run { .. })), "{answer:?}");
    Ok(())
}

#[test]
fn a_size_that_cannot_be_made_is_refused_at_once() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let file = moving(&ffmpeg, "probe-size", 10, 1)?;
    for size in [Size::new(0, 10), Size::new(9000, 10), Size::new(8192, 8192)] {
        let options = PlayerOptions {
            size: Some(size),
            ..PlayerOptions::default()
        };
        let answer = VideoPlayer::open(&ffmpeg, &file, options);
        assert!(matches!(answer, Err(VideoError::Size { .. })), "{size:?}");
    }
    Ok(())
}
