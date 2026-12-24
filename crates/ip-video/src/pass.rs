//! One pass of the video: frames of one process, each shown when it is due.

use std::sync::Arc;
use std::time::{Duration, Instant};

use ip_frame::{AlphaType, Frame, PixelFormat};

use crate::decoder::{Decoder, Ending, Next};
use crate::worker::{Pass, Worker};
use crate::{Size, VideoFrame, schedule};

/// Longest wait without looking whether the player was stopped or resized.
const SLICE: Duration = Duration::from_millis(100);

/// How a pass ended, with the frames it showed.
pub(crate) enum Outcome {
    /// The player was stopped, or wants another size.
    Interrupted,
    /// The process closed its output; `success` if it ended well, `clean` if it also wrote
    /// no error.
    Ended {
        frames: u64,
        success: bool,
        clean: bool,
        reason: String,
    },
    /// The process went silent and was killed.
    Stalled { frames: u64, reason: String },
}

impl Outcome {
    /// A pass that never began.
    pub(crate) fn failed(reason: String) -> Self {
        Self::Ended {
            frames: 0,
            success: false,
            clean: false,
            reason,
        }
    }
}

impl Worker {
    pub(crate) fn play(&mut self, pass: Pass, size: Size, generation: u64) -> Outcome {
        let Pass {
            decoder,
            repetitions,
        } = pass;
        let rate = self.job.info.frame_rate;
        let mut frames = 0;
        let mut silent = Duration::ZERO;
        while !self.shared.over(generation) {
            match decoder.next(SLICE) {
                Next::Frame(pixels) => {
                    silent = Duration::ZERO;
                    let play = self.play_frames();
                    let position = schedule::position(rate, frames, play, repetitions);
                    if !self.show(pixels, size, generation, position) {
                        break;
                    }
                    frames += 1;
                    self.prepare(size, generation, frames, repetitions);
                }
                Next::Nothing => {
                    silent += SLICE;
                    if silent >= self.patience(frames) {
                        let reason = format!("no frame for {:.1} s", silent.as_secs_f32());
                        return Outcome::Stalled { frames, reason };
                    }
                }
                Next::Ended => return self.ended(decoder, frames, generation),
            }
        }
        Outcome::Interrupted
    }

    /// The outcome of a process that closed its output.
    fn ended(&self, decoder: Decoder, frames: u64, generation: u64) -> Outcome {
        let pause = |time| self.shared.sleep(time, generation);
        let Some(Ending { success, said }) = decoder.finish(pause) else {
            return Outcome::Interrupted;
        };
        let clean = success && said.trim().is_empty();
        let reason = match said.is_empty() {
            true => "ffmpeg ended with no frame".to_owned(),
            false => said,
        };
        Outcome::Ended {
            frames,
            success,
            clean,
            reason,
        }
    }

    /// The first frame of a process waits for the file to be opened too.
    fn patience(&self, frames: u64) -> Duration {
        match frames {
            0 => self.job.options.start_timeout,
            _ => self.job.options.stall_timeout,
        }
    }

    /// Waits for the moment of a frame and publishes it; `false` if interrupted.
    fn show(&mut self, pixels: Vec<u8>, size: Size, generation: u64, position: Duration) -> bool {
        let wait = self.clock.delay(Instant::now());
        if !self.shared.sleep(wait, generation) {
            return false;
        }
        if self.shared.hold(generation) {
            // The beat starts again with this frame.
            self.clock.restart(Instant::now());
            self.clock.delay(Instant::now());
        }
        let (format, alpha) = (PixelFormat::Bgra8888, AlphaType::Opaque);
        match Frame::new(size.width, size.height, format, alpha, pixels) {
            Ok(picture) => self.publish(picture, generation, position),
            Err(error) => self.shared.change(|s| s.failed = Some(error.to_string())),
        }
        !self.shared.over(generation)
    }

    fn publish(&mut self, picture: Frame, generation: u64, position: Duration) {
        self.sequence += 1;
        let frame = VideoFrame {
            picture: Arc::new(picture),
            position,
            sequence: self.sequence,
        };
        if let Some(old) = self.shared.publish(frame, generation) {
            self.pool.give_back(old);
        }
    }
}
