//! Why a video cannot be played, in words meant for the user.

use std::io;
use std::path::PathBuf;

/// What can go wrong with a video.
#[derive(Debug, thiserror::Error)]
pub enum VideoError {
    /// No `ffmpeg` where it is looked for: beside the program and, but on Windows, in
    /// `PATH`, which the elevated program does not look into there.
    #[cfg_attr(
        windows,
        error(
            "FFmpeg was not found: put ffmpeg.exe and ffprobe.exe next to \
             infopanel-rs.exe to play videos"
        )
    )]
    #[cfg_attr(
        not(windows),
        error(
            "FFmpeg was not found: put ffmpeg next to InfoPanel, or add it to PATH, \
             to play videos"
        )
    )]
    FfmpegNotFound,
    /// An `ffmpeg` built without the encoder of raw pictures.
    #[error(
        "{} cannot write raw pictures (it is built without encoders): use a full FFmpeg \
         build to play videos",
        .0.display()
    )]
    CannotWriteFrames(PathBuf),
    /// The path names no file.
    #[error("the video file {} does not exist", .0.display())]
    FileNotFound(PathBuf),
    /// The file holds no video stream.
    #[error("{} has no video in it", .0.display())]
    NoVideo(PathBuf),
    /// A path of another computer or of a device.
    #[error(
        "{} is a network or device path, which is not opened: map the share to a drive \
         letter and use that",
        .0.display()
    )]
    NetworkPath(PathBuf),
    /// A list that leads to the network or to a device.
    #[error("{} lists network streams or network paths, which are not opened", .0.display())]
    NetworkList(PathBuf),
    /// An HLS list, or an `.m3u` that leads to another list.
    #[error(
        "{} is an HLS list or a list of lists, which is not played: point to the video \
         file itself",
        .0.display()
    )]
    HlsList(PathBuf),
    /// The video an `.m3u` lists first cannot be played. Why, and which it is, is not
    /// said: see `playlist`.
    #[error(
        "the first video of the list {} cannot be played: check that it is there and \
         that it is an MP4, MOV, MKV, WebM or AVI file",
        .0.display()
    )]
    ListedVideo(PathBuf),
    /// FFmpeg cannot make sense of the file.
    #[error("{} cannot be read as a video: {reason}", .file.display())]
    Unreadable {
        /// The video.
        file: PathBuf,
        /// What FFmpeg said.
        reason: String,
    },
    /// A program could not be run.
    #[error("cannot run {}: {source}", .program.display())]
    Run {
        /// The program.
        program: PathBuf,
        /// What the system said.
        source: io::Error,
    },
    /// Frames of this size cannot be made.
    #[error("a video frame of {width} by {height} pixels is not possible")]
    Size {
        /// Width asked for, or of the video.
        width: u32,
        /// Height asked for, or of the video.
        height: u32,
    },
    /// The player never got a picture and no longer tries: it has to be opened again.
    #[error("the video was given up and has to be opened again: {0}")]
    GivenUp(String),
    /// The thread that plays the video could not be started.
    #[error("cannot start the video thread: {0}")]
    Thread(#[source] io::Error),
}
