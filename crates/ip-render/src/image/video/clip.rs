//! One video in use: where it is between being asked for and being let go.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use ip_video::VideoPlayer;

use super::playing::Playing;
use super::reaper::Finish;
use super::volume::Heard;

pub(super) enum State {
    /// The file is being read.
    Opening(Receiver<Result<VideoPlayer, String>>),
    Playing(Box<Playing>),
    /// Reported, and not tried again for as long as it is asked for.
    Failed,
}

/// A video let go while it is opened is waited for, or its `ffmpeg` would outlive it.
impl Finish for State {
    fn ready(&mut self) -> bool {
        match self {
            // The player that arrives is dropped here.
            Self::Opening(coming) => !matches!(coming.try_recv(), Err(TryRecvError::Empty)),
            Self::Playing(_) | Self::Failed => true,
        }
    }
}

pub(super) struct Clip {
    pub(super) state: State,
    pub(super) used: Duration,
    pub(super) heard: Heard,
}

impl Clip {
    pub(super) fn new(state: State, now: Duration) -> Self {
        Self {
            state,
            used: now,
            heard: Heard::default(),
        }
    }
}
