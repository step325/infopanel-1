//! The video source handed to the rest of the program.

use std::path::Path;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::playlist;
use crate::shared::Shared;
use crate::worker::{Job, Worker};
use crate::{Ffmpeg, Size, VideoError, VideoFrame, VideoInfo};

/// How a video is played.
#[derive(Debug, Clone)]
pub struct PlayerOptions {
    /// Size of the frames; `None` for the size of the video.
    pub size: Option<Size>,
    /// Start paused, on the first picture.
    pub paused: bool,
    /// Longest wait for the first frame of a process.
    pub start_timeout: Duration,
    /// Longest wait for any other frame before the process is taken as hung.
    pub stall_timeout: Duration,
    /// Wait before starting again after a failure.
    pub retry_delay: Duration,
    /// Processes in a row without a frame after which a video that never played is
    /// given up. One that did play is reported as retrying, and tried again with the wait
    /// doubling up to 30 seconds.
    pub attempts: u32,
}

impl Default for PlayerOptions {
    fn default() -> Self {
        Self {
            size: None,
            paused: false,
            start_timeout: Duration::from_secs(10),
            stall_timeout: Duration::from_secs(5),
            retry_delay: Duration::from_secs(2),
            attempts: 3,
        }
    }
}

/// What a player is doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerState {
    /// No frame yet.
    Starting,
    /// Frames are coming.
    Playing,
    /// Held on a picture.
    Paused,
    /// It was playing and no frame comes any more: it goes on trying, with what
    /// `ffmpeg` said last. The latest frame stays.
    Retrying(String),
    /// It never played and was given up, with what `ffmpeg` said last. Open it again.
    Failed(String),
}

/// A video played in a loop, without sound.
///
/// A thread of its own reads `ffmpeg` at the pace of the video and keeps the latest
/// frame: ask for it whenever the panel is drawn. Dropping the player ends the thread and
/// the processes.
///
/// There is one size at a time: with several consumers, ask for the largest and scale
/// down where it is drawn.
#[derive(Debug)]
pub struct VideoPlayer {
    info: VideoInfo,
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
}

impl VideoPlayer {
    /// Reads the video, then plays it. Blocks while the file is looked at.
    pub fn open(ffmpeg: &Ffmpeg, file: &Path, options: PlayerOptions) -> Result<Self, VideoError> {
        if let Some(size) = options.size {
            size.frame_bytes()?;
        }
        let target = playlist::target(file)?;
        let info = ffmpeg
            .read(&target.video)
            .map_err(|error| target.told(error))?;
        ffmpeg.check_raw_video()?;
        let size = options.size.unwrap_or(info.size);
        size.frame_bytes()?;
        let shared = Arc::new(Shared::new(size, options.paused));
        let job = Job {
            program: ffmpeg.program().to_owned(),
            listed: target.listed(),
            file: target.video,
            info,
            options,
        };
        let worker = Worker::new(job, Arc::clone(&shared));
        let thread = thread::Builder::new().name("video".into());
        let worker = thread
            .spawn(move || worker.run())
            .map_err(VideoError::Thread)?;
        Ok(Self {
            info,
            shared,
            worker: Some(worker),
        })
    }

    /// The video as it is in the file.
    pub fn info(&self) -> VideoInfo {
        self.info
    }

    /// Size asked for the frames.
    pub fn size(&self) -> Size {
        self.shared.lock().size
    }

    /// Asks for another size, `None` for the size of the video. `ffmpeg` is started
    /// again, from the beginning of the video: call it when a size has settled. Until the
    /// first new frame the latest one keeps the old size. A player that has
    /// [`Failed`](PlayerState::Failed) does not start again: it answers with an error.
    pub fn resize(&self, size: Option<Size>) -> Result<(), VideoError> {
        let size = size.unwrap_or(self.info.size);
        size.frame_bytes()?;
        if let PlayerState::Failed(reason) = self.state() {
            return Err(VideoError::GivenUp(reason));
        }
        self.shared.change(|state| {
            if state.size != size {
                state.size = size;
                state.generation += 1;
            }
        });
        Ok(())
    }

    /// Holds the picture, or goes on from it.
    pub fn set_paused(&self, paused: bool) {
        self.shared.change(|state| state.paused = paused);
    }

    /// Whether a pause was asked.
    pub fn is_paused(&self) -> bool {
        self.shared.lock().paused
    }

    /// The latest frame, if any has come.
    pub fn latest(&self) -> Option<VideoFrame> {
        self.shared.lock().latest.clone()
    }

    /// The latest frame once it is newer than `sequence` (0 for any), waiting at most
    /// `limit` for it.
    pub fn wait_newer(&self, sequence: u64, limit: Duration) -> Option<VideoFrame> {
        self.shared.newer(sequence, limit)
    }

    /// What the player is doing.
    pub fn state(&self) -> PlayerState {
        let state = self.shared.lock();
        if let Some(reason) = &state.failed {
            return PlayerState::Failed(reason.clone());
        }
        match (&state.trouble, state.paused, &state.latest) {
            (Some(reason), _, _) => PlayerState::Retrying(reason.clone()),
            (None, true, _) => PlayerState::Paused,
            (None, false, None) => PlayerState::Starting,
            (None, false, Some(_)) => PlayerState::Playing,
        }
    }
}

impl Drop for VideoPlayer {
    fn drop(&mut self) {
        self.shared.change(|state| state.stopped = true);
        if let Some(worker) = self.worker.take() {
            // A thread that panicked has already dropped its processes.
            let _ = worker.join();
        }
    }
}
