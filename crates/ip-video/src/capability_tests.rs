//! Both listings were printed by `ffmpeg -encoders` (observed): FFmpeg 9.1 on Linux,
//! shortened here, and the `ffmpeg.exe` that the original program ships.

use super::has_raw_video;

#[test]
fn a_full_build_lists_the_raw_video_encoder() {
    let full = "Encoders:\n V..... = Video\n ------\n \
V....D r210                 Uncompressed RGB 10-bit\n \
VF...D rawvideo             raw video\n V....D roq                  id RoQ video\n";
    assert!(has_raw_video(full));
}

#[test]
fn the_build_of_the_original_has_no_encoder_at_all() {
    let empty = "Encoders:\r\n V..... = Video\r\n A..... = Audio\r\n S..... = Subtitle\r\n \
.F.... = Frame-level multithreading\r\n ..S... = Slice-level multithreading\r\n \
...X.. = Codec is experimental\r\n ....B. = Supports draw_horiz_band\r\n \
.....D = Supports direct rendering method 1\r\n ------\r\n";
    assert!(!has_raw_video(empty));
}
