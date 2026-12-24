//! The bytes of the frames of one open panel, made once: the drawing side may
//! make them ahead, beside the transfer, and an unchanged frame is not made
//! again.

use std::collections::VecDeque;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ip_frame::{Frame, JpegEncoder, JpegError};

use crate::{FramePreparer, PanelError};

/// The encoder of the application, shared by its panels.
pub type SharedEncoder = Arc<dyn JpegEncoder + Send + Sync>;

/// How one family makes the bytes of a frame.
pub(crate) trait Recipe: Send + Sync {
    /// The settings that change the bytes.
    type Look: Clone + PartialEq + Send;

    /// The bytes to send for `frame`.
    fn make(&self, frame: &Frame, look: Self::Look) -> Result<Vec<u8>, PanelError>;
}

type Outcome = Result<Arc<Vec<u8>>, PanelError>;

/// The picture being sent and the one the drawing side has prepared after it.
const KEPT: usize = 2;

struct Cache<L> {
    look: L,
    /// The last outcomes by frame version and look, so that a picture that does
    /// not fit is not tried again. A failure of the encoder is not kept: it may
    /// pass.
    done: VecDeque<((u64, L), Outcome)>,
}

pub(crate) struct Prepared<R: Recipe> {
    recipe: R,
    cache: Mutex<Cache<R::Look>>,
}

impl<R: Recipe> Prepared<R> {
    pub(crate) fn new(recipe: R, look: R::Look) -> Self {
        let done = VecDeque::new();
        let cache = Mutex::new(Cache { look, done });
        Self { recipe, cache }
    }

    fn cache(&self) -> MutexGuard<'_, Cache<R::Look>> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Changes the settings of the frames that follow.
    pub(crate) fn change(&self, change: impl FnOnce(&mut R::Look)) {
        change(&mut self.cache().look);
    }

    /// Makes the bytes of `frame`, kept nowhere. A panic of the encoder is an
    /// encoder that failed.
    pub(crate) fn make(&self, frame: &Frame, look: R::Look) -> Result<Vec<u8>, PanelError> {
        let attempt = AssertUnwindSafe(|| self.recipe.make(frame, look));
        catch_unwind(attempt).unwrap_or_else(|_| {
            let panicked = JpegError::Encoder("the encoder panicked".to_owned());
            Err(panicked.into())
        })
    }

    /// The bytes of a frame with the settings of now.
    pub(crate) fn of(&self, frame: &Frame) -> Outcome {
        let key = {
            let cache = self.cache();
            let key = (frame.version(), cache.look.clone());
            if let Some((_, outcome)) = cache.done.iter().find(|(of, _)| *of == key) {
                return outcome.clone();
            }
            key
        };
        // Made without the lock: the transfer of one picture must not wait for
        // the encoding of the next.
        let outcome: Outcome = self.make(frame, key.1.clone()).map(Arc::new);
        if matches!(outcome, Err(PanelError::Jpeg(JpegError::Encoder(_)))) {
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

impl<R: Recipe> FramePreparer for Prepared<R> {
    fn prepare(&self, frame: &Frame) {
        // The send of the frame reports a failure, kept or met again.
        let _ = self.of(frame);
    }
}
