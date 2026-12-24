//! The JPEG of the frames, under the limit of the screen.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ip_frame::{
    ByteLimit, Frame, JpegEncoder, JpegError, JpegSettings, QualityDrop, encode_within,
};

use crate::FramePreparer;

/// The encoder of the application, shared by its panels.
pub type SharedEncoder = Arc<dyn JpegEncoder + Send + Sync>;

/// Version of a frame and quality asked for it.
type Key = (u64, u8);
type Outcome = Result<Arc<Vec<u8>>, JpegError>;

/// The picture being sent and the one the drawing side has prepared after it.
const KEPT: usize = 2;

struct Cache {
    /// Saved quality of the panel.
    quality: u8,
    /// The last outcomes: an unchanged frame is not encoded again, above all
    /// when it does not fit. A failure of the encoder is not kept: it may pass.
    done: VecDeque<(Key, Outcome)>,
}

pub(super) struct Pictures {
    encoder: SharedEncoder,
    limit: Option<usize>,
    cache: Mutex<Cache>,
}

impl Pictures {
    pub(super) fn new(encoder: SharedEncoder, limit: Option<usize>) -> Self {
        let cache = Mutex::new(Cache {
            quality: 90,
            done: VecDeque::new(),
        });
        Self {
            encoder,
            limit,
            cache,
        }
    }

    fn cache(&self) -> MutexGuard<'_, Cache> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn set_quality(&self, quality: u8) {
        self.cache().quality = quality;
    }

    /// Encodes at `quality`, lower and lower while the limit is exceeded. A
    /// panic of the encoder is an encoder that failed.
    pub(super) fn encode(&self, frame: &Frame, quality: u8) -> Result<Vec<u8>, JpegError> {
        let attempt = AssertUnwindSafe(|| self.fitted(frame, JpegSettings::new(quality)));
        catch_unwind(attempt)
            .unwrap_or_else(|_| Err(JpegError::Encoder("the encoder panicked".to_owned())))
    }

    fn fitted(&self, frame: &Frame, settings: JpegSettings) -> Result<Vec<u8>, JpegError> {
        let Some(max_bytes) = self.limit else {
            return self.encoder.encode(frame, settings);
        };
        let limit = ByteLimit::new(max_bytes, QualityDrop::Jonsbo);
        let fitted = encode_within(self.encoder.as_ref(), frame, settings, limit)?;
        Ok(fitted.data)
    }

    /// The picture of a frame at the saved quality.
    pub(super) fn of(&self, frame: &Frame) -> Outcome {
        let key = {
            let cache = self.cache();
            let key = (frame.version(), cache.quality);
            if let Some((_, outcome)) = cache.done.iter().find(|(of, _)| *of == key) {
                return outcome.clone();
            }
            key
        };
        // Encoded without the lock: the transfer of one picture must not wait
        // for the encoding of the next.
        let outcome: Outcome = self.encode(frame, key.1).map(Arc::new);
        if matches!(outcome, Err(JpegError::Encoder(_))) {
            return outcome;
        }
        let mut cache = self.cache();
        cache.done.push_back((key, outcome.clone()));
        if cache.done.len() > KEPT {
            cache.done.pop_front();
        }
        outcome
    }
}

impl FramePreparer for Pictures {
    fn prepare(&self, frame: &Frame) {
        // The send of the frame reports a failure, kept or met again.
        let _ = self.of(frame);
    }
}
