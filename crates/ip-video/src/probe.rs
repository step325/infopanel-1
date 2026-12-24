//! Size, rate and duration of a video, from `ffprobe` if there is one, and otherwise
//! from what `ffmpeg` writes about its input.

mod banner;
mod report;

use std::path::Path;
use std::time::Duration;

use self::banner::Banner;
use crate::{Ffmpeg, VideoError, VideoInfo, args, playlist, process};

/// Longest a program may take to describe a file, on a slow disk too.
const LIMIT: Duration = Duration::from_secs(20);

fn has_sound(ffprobe: &Path, file: &Path) -> bool {
    let answer = process::run(ffprobe, &args::sound(file), LIMIT);
    answer.is_ok_and(|output| output.stdout.contains("[STREAM]"))
}

impl Ffmpeg {
    /// Reads the video without playing it. Blocks while a program looks at the file.
    /// For an `.m3u` list, reads its first entry.
    pub fn probe(&self, file: &Path) -> Result<VideoInfo, VideoError> {
        let target = playlist::target(file)?;
        self.read(&target.video).map_err(|error| target.told(error))
    }

    /// Reads a video that is not a list to be opened here.
    pub(crate) fn read(&self, file: &Path) -> Result<VideoInfo, VideoError> {
        if !file.is_file() {
            return Err(VideoError::FileNotFound(file.to_owned()));
        }
        match self.ask_ffprobe(file) {
            Some(answer) => answer,
            None => self.ask_ffmpeg(file),
        }
    }

    /// `None` when there is no `ffprobe` or it could not answer.
    fn ask_ffprobe(&self, file: &Path) -> Option<Result<VideoInfo, VideoError>> {
        let program = self.ffprobe()?;
        let output = process::run(program, &args::report(file), LIMIT).ok()?;
        if !output.success {
            return None;
        }
        let Some(mut info) = report::parse(&output.stdout) else {
            return Some(Err(VideoError::NoVideo(file.to_owned())));
        };
        // Then the passes count the frames of the video.
        if report::in_doubt(&output.stdout) && has_sound(program, file) {
            info.video_length = None;
        }
        Some(Ok(info))
    }

    fn ask_ffmpeg(&self, file: &Path) -> Result<VideoInfo, VideoError> {
        let program = self.program();
        let output = process::run(program, &args::banner(file), LIMIT).map_err(|source| {
            let program = program.to_owned();
            VideoError::Run { program, source }
        })?;
        match banner::parse(&output.stderr) {
            Banner::Video(info) => Ok(info),
            Banner::NoVideo => Err(VideoError::NoVideo(file.to_owned())),
            Banner::Unreadable => {
                let said = output.stderr.lines().rev().find(|l| !l.trim().is_empty());
                // A list or another kind of file: the last line would not say which.
                let other = output.stderr.contains("Format not on whitelist");
                let said = match other {
                    true => Some("it is not an MP4, MOV, MKV, WebM or AVI file"),
                    false => said,
                };
                let reason = said.unwrap_or("ffmpeg said nothing").trim().to_owned();
                let file = file.to_owned();
                Err(VideoError::Unreadable { file, reason })
            }
        }
    }
}
