//! Videos played by an `ffmpeg` process that sends raw frames on a pipe: the source of
//! video backgrounds and of the videos inside image elements.
//!
//! [`classify`] tells which image paths are videos, [`Ffmpeg::locate`] finds the programs,
//! [`Ffmpeg::probe`] reads size, rate and duration, and [`VideoPlayer::open`] plays a file
//! in a loop and hands out its latest [`VideoFrame`] with the instant it belongs to.
//!
//! Limits of this first version:
//! - **No sound.** The volume of the elements is ignored.
//! - **Files only.** `rtsp` and `http` videos are recognised and not played.
//! - Software decoding only.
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
mod pass;
mod player;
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
