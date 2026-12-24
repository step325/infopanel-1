//! A video that does not say its colour matrix is converted as the original does:
//! BT.601 up to 576 lines, BT.709 above (`VideoStream.Refresh` of FlyleafLib, observed
//! by `tools/oracle/video-player`).

mod common;

use common::{TestResult, ffmpeg, frames, make, scratch};
use ip_video::{Ffmpeg, PlayerOptions, Size, VideoPlayer};

#[test]
fn an_hd_video_without_a_matrix_is_converted_with_bt709() -> TestResult {
    let Some(ffmpeg) = ffmpeg() else {
        return Ok(());
    };
    // Pure red, written with BT.709 and no label.
    let file = scratch("colour")?.join("hd-unlabelled.mp4");
    let red = "color=c=red:size=1280x720:rate=10:duration=2";
    let unlabelled = "format=rgb24,scale=out_color_matrix=bt709,format=yuv420p,\
                      setparams=colorspace=unknown";
    let input = ["-f", "lavfi", "-i", red, "-vf", unlabelled];
    let codec = ["-c:v", "mpeg4", "-q:v", "2"];
    make(&ffmpeg, &file, &[input.as_slice(), &codec].concat())?;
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
        assert!(pixel[2] > 246, "{pixel:?}");
    }
    Ok(())
}
