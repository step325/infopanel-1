//! What comes from the threads that open the videos, and what goes wrong with one.

use std::sync::mpsc::{RecvTimeoutError, TryRecvError};
use std::time::{Duration, Instant};

use ip_video::VideoPlayer;

use super::playing::Playing;
use super::{State, Videos};
use crate::image::store::ImageLoadError;

/// Failures kept for whoever writes the log.
const ERRORS_KEPT: usize = 100;
const LOST: &str = "the video could not be opened";

pub(super) fn report(errors: &mut Vec<ImageLoadError>, path: &str, reason: String) {
    if errors.len() < ERRORS_KEPT {
        let source = path.to_owned();
        // What `ffmpeg` said may take several lines, and the log has one for each.
        let reason = reason.replace(['\r', '\n'], " ");
        errors.push(ImageLoadError { source, reason });
    }
}

fn opened(
    errors: &mut Vec<ImageLoadError>,
    path: &str,
    player: Result<VideoPlayer, String>,
) -> State {
    match player {
        Ok(player) => State::Playing(Box::new(Playing::new(player))),
        Err(reason) => {
            report(errors, path, reason);
            State::Failed
        }
    }
}

impl Videos {
    /// Takes the videos that have been opened.
    pub(crate) fn receive(&mut self) {
        for (path, clip) in &mut self.clips {
            let State::Opening(coming) = &clip.state else {
                continue;
            };
            let player = match coming.try_recv() {
                Ok(player) => player,
                Err(TryRecvError::Empty) => continue,
                Err(TryRecvError::Disconnected) => Err(LOST.to_owned()),
            };
            clip.state = opened(&mut self.errors, path, player);
        }
    }

    /// Whether a video asked for has not given its first frame yet.
    pub(crate) fn pending(&self) -> bool {
        self.clips.values().any(|clip| match &clip.state {
            State::Opening(_) => true,
            State::Playing(playing) => playing.waiting(),
            State::Failed => false,
        })
    }

    /// Waits for the videos to be opened and to give a frame; `false` when the time
    /// runs out.
    pub(crate) fn wait(&mut self, timeout: Duration) -> bool {
        let started = Instant::now();
        let left = || timeout.saturating_sub(started.elapsed());
        let mut all = true;
        for (path, clip) in &mut self.clips {
            if let State::Opening(coming) = &clip.state {
                let player = match coming.recv_timeout(left()) {
                    Ok(player) => player,
                    Err(RecvTimeoutError::Timeout) => return false,
                    Err(RecvTimeoutError::Disconnected) => Err(LOST.to_owned()),
                };
                clip.state = opened(&mut self.errors, path, player);
            }
            if let State::Playing(playing) = &clip.state {
                all &= playing.wait(left());
            }
        }
        all
    }
}
