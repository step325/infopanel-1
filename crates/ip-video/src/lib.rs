//! Videos played by an `ffmpeg` process that sends raw frames on a pipe: the source of
//! video backgrounds and of the videos inside image elements.
//!
//! [`classify`] tells which image paths are videos, [`Ffmpeg::locate`] finds the programs,
//! [`Ffmpeg::probe`] reads size, rate and duration, and [`VideoPlayer::open`] plays a file
//! in a loop and hands out its latest [`VideoFrame`] with the instant it belongs to.
//!
//! Limits of this first version:
//! - **No sound.** The volume of the elements is ignored.
//! - **Files only.** `rtsp` and `http` videos are recognised and not played, and neither
//!   is an `.m3u` whose first entry is an address.
//! - **MP4, MOV, MKV, WebM and AVI only**, told by what is in the file: FFmpeg is not let
//!   open anything else, because lists (HLS, DASH, concat…) name other files, under any
//!   name. So no `.m3u8` and no `.m3u` that leads to another list, which the original
//!   plays.
//! - **No network paths.** `\\server\share\…`, `\\?\…`, `\\.\…` and `file:` addresses of
//!   another computer are not opened, as a file or as an entry of a list, because opening
//!   one on Windows hands the server the credentials of the user; a share mapped to a
//!   drive letter is. Nor is a path that ends in the name of a device (`COM3.mp4`). The
//!   original opens them.
//! - **No video bar.** The progress line and the times that the original draws over a
//!   video (`Drawing/PanelDraw.cs`) are deferred.
//! - **No HDR.** PQ and HLG videos are not tone mapped (the original applies Hable):
//!   they look washed out.
//! - Software decoding only.
//! - **The position of a short video with sound is approximate.** One process plays a
//!   video under two seconds several times over, and `ffmpeg` may send the last frame
//!   twice at a seam: from there [`VideoFrame::position`] runs ahead of the picture by up
//!   to one frame for each seam, until the next process.
//!
//! Differences from the original, on purpose: the size of a video turned by a quarter is
//! the one it is shown with (see [`VideoInfo`]), and a relative entry of an `.m3u` is
//! taken from the folder of the list.
//!
//! As in the original, the color matrix of a video is taken from the file only when it
//! says `bt709`, `bt470bg`, `bt2020nc` or `bt2020c`; any other video, one labelled
//! `smpte170m` included, is read as BT.601 up to 576 lines and as BT.709 above.
//!
//! FFmpeg is not built in: a full build, beside the program or in `PATH`, is run, with the path of
//! the video as an argument of its own, never through a shell. If this program dies, however
//! it dies, the pipe closes and the next write of `ffmpeg` fails, so it ends by itself.
//! This was observed on Linux; on Windows it is expected and has not been tried.

mod args;
mod capability;
mod decoder;
mod error;
mod frame;
mod info;
mod location;
mod measure;
mod pass;
mod player;
mod playlist;
mod probe;
mod process;
mod schedule;
mod shared;
mod tools;
mod worker;

pub use error::VideoError;
pub use frame::VideoFrame;
pub use info::{Rate, Size, VideoInfo};
pub use location::{VideoLocation, classify};
pub use player::{PlayerOptions, PlayerState, VideoPlayer};
pub use tools::{Ffmpeg, search_dirs};
