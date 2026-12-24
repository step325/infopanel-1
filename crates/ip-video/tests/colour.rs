//! The colour matrix is chosen as the original does: the file is believed when it says
//! bt709, bt470bg, bt2020nc or bt2020c; any other video is BT.601 up to 576 lines and
//! BT.709 above (`VideoStream.Refresh` of FlyleafLib, observed by
//! `tools/oracle/video-player`).

mod common;

use common::{TestResult, ffmpeg, frames, make, scratch};
use ip_video::{Ffmpeg, PlayerOptions, Size, VideoPlayer};

/// Pure red of 1280x720 written with BT.709 and labelled `label`, read back as BT.709.
fn red_stays_red(name: &str, label: &str, codec: &[&str]) -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    let file = scratch("colour")?.join(name);
    let red = "color=c=red:size=1280x720:rate=10:duration=2";
    let filter = format!(
        "format=rgb24,scale=out_color_matrix=bt709,format=yuv420p,setparams=colorspace={label}"
    );
    let input = ["-f", "lavfi", "-i", red, "-vf", &filter];
    make(&ffmpeg, &file, &[input.as_slice(), codec].concat())?;
    let alone = Ffmpeg::new(ffmpeg.program().to_owned(), None);
    let options = PlayerOptions {
        size: Some(Size::new(64, 48)),
        ..PlayerOptions::default()
    };
    for programs in [&ffmpeg, &alone] {
        let player = VideoPlayer::open(programs, &file, options.clone())?;
        let got = frames(&player, 0, 1)?;
        let pixel = &got[0].picture.data()[..4];
        // BT.601 gives a red of about 228.
        assert!(pixel[2] > 246, "{label}: {pixel:?}");
    }
    Ok(())
}

#[test]
fn an_hd_video_without_a_matrix_is_converted_with_bt709() -> TestResult {
    let codec = ["-c:v", "mpeg4", "-q:v", "2"];
    red_stays_red("hd-unlabelled.mp4", "unknown", &codec)
}

/// `smpte170m` is BT.601 under another name, and the original does not read it.
#[test]
fn an_hd_video_labelled_smpte170m_is_converted_with_bt709() -> TestResult {
    let codec = ["-c:v", "ffv1"];
    red_stays_red("hd-smpte170m.mkv", "smpte170m", &codec)
}
