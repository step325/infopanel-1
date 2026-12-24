//! The thread that plays: one process for each pass of the video, the next one started
//! a little before the end so that the loop has no gap.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::decoder::Decoder;
use crate::frame::Pool;
use crate::pass::Outcome;
use crate::schedule::{self, Clock};
use crate::shared::Shared;
use crate::{PlayerOptions, Size, VideoInfo, args};

/// Least time between two processes, whatever the file makes them do.
const SPACING: Duration = Duration::from_millis(500);

/// What is being played.
pub(crate) struct Job {
    pub(crate) program: PathBuf,
    pub(crate) file: PathBuf,
    pub(crate) info: VideoInfo,
    pub(crate) options: PlayerOptions,
}

pub(crate) struct Worker {
    pub(crate) job: Job,
    pub(crate) shared: Arc<Shared>,
    pub(crate) pool: Arc<Pool>,
    pub(crate) clock: Clock,
    /// Process of the next pass, with the generation it was started for.
    next: Option<(u64, Decoder)>,
    started: Option<Instant>,
    /// Frames of a pass: from the header, then from what a whole pass sent.
    expected: Option<u64>,
    /// Passes in a row that gave no frame.
    failures: u32,
    pub(crate) sequence: u64,
}

impl Worker {
    pub(crate) fn new(job: Job, shared: Arc<Shared>) -> Self {
        Self {
            clock: Clock::new(job.info.frame_rate, Instant::now()),
            expected: schedule::expected_frames(&job.info),
            job,
            shared,
            pool: Arc::default(),
            next: None,
            started: None,
            failures: 0,
            sequence: 0,
        }
    }

    /// Plays until the player is dropped or the video is given up.
    pub(crate) fn run(mut self) {
        while let Some((size, generation)) = self.shared.wanted() {
            self.one_pass(size, generation);
        }
    }

    fn one_pass(&mut self, size: Size, generation: u64) {
        let ready = self.next.take().filter(|(g, _)| *g == generation);
        let decoder = match ready {
            Some((_, decoder)) => Ok(decoder),
            None if !self.shared.sleep(self.spacing_left(), generation) => return,
            None => self.start(size),
        };
        let outcome = match decoder {
            Ok(decoder) => self.play(decoder, size, generation),
            Err(error) => Outcome::failed(format!("cannot run ffmpeg: {error}")),
        };
        self.after(outcome, generation);
    }

    fn after(&mut self, outcome: Outcome, generation: u64) {
        match outcome {
            Outcome::Interrupted => {
                self.next = None;
                self.failures = 0;
            }
            Outcome::Ended { frames, .. } if frames > 0 => {
                self.expected = Some(frames);
                self.failures = 0;
            }
            Outcome::Stalled { frames, .. } if frames > 0 => {
                self.next = None;
                self.failures = 0;
                self.shared.sleep(self.job.options.retry_delay, generation);
            }
            Outcome::Ended { reason, .. } | Outcome::Stalled { reason, .. } => {
                self.next = None;
                self.failures += 1;
                if self.failures >= self.job.options.attempts {
                    self.shared.change(|s| s.failed = Some(reason));
                } else {
                    self.shared.sleep(self.job.options.retry_delay, generation);
                }
            }
        }
    }

    fn spacing_left(&self) -> Duration {
        let since = self.started.map(|at| at.elapsed());
        since.map_or(Duration::ZERO, |since| SPACING.saturating_sub(since))
    }

    fn start(&mut self, size: Size) -> std::io::Result<Decoder> {
        let info = self.job.info;
        let repetitions = schedule::repetitions(info.duration);
        let args = args::playback(&self.job.file, size, info.frame_rate, repetitions);
        let length = size.frame_bytes().map_err(std::io::Error::other)?;
        self.started = Some(Instant::now());
        Decoder::start(&self.job.program, &args, length, Arc::clone(&self.pool))
    }

    /// Starts the process of the next pass when this one is about to end.
    pub(crate) fn prepare(&mut self, size: Size, generation: u64, done: u64) {
        let due = schedule::prestart_due(done, self.expected, self.job.info.frame_rate);
        if self.next.is_none() && due && self.spacing_left().is_zero() {
            // A failure here is met again, and counted, when the pass begins.
            self.next = self.start(size).ok().map(|d| (generation, d));
        }
    }
}
