//! One size elements show, and what is being done about it.

use std::time::Duration;

use super::Rendition;

/// A drawing made smaller for lack of room is not asked at its size again before this.
const LARGER: Duration = Duration::from_secs(2);

/// What is being done about one size.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum State {
    /// Nothing: what is here is the file at this size, or smaller for lack of room.
    Done,
    /// To be asked.
    Due,
    /// On its way under this ticket, with this many bytes set aside for it. A `stale`
    /// one was asked of the file as it was before.
    Asked {
        ticket: u64,
        reserved: usize,
        stale: bool,
    },
    /// The helper does not draw it.
    Failed,
}

/// One size elements show.
pub(super) struct Slot {
    pub(super) drawn: Option<Rendition>,
    pub(super) used: Duration,
    pub(super) state: State,
    larger_after: Duration,
}

impl Slot {
    pub(super) fn new(now: Duration) -> Self {
        Self {
            drawn: None,
            used: now,
            state: State::Due,
            larger_after: now,
        }
    }

    pub(super) fn ask(&mut self, ticket: u64, reserved: usize, now: Duration) {
        self.state = State::Asked {
            ticket,
            reserved,
            stale: false,
        };
        self.larger_after = now + LARGER;
    }

    pub(super) fn stale(&self) -> bool {
        matches!(self.state, State::Asked { stale: true, .. })
    }

    /// Whether what is there for `size` is a smaller drawing, worth replacing only by a
    /// whole one.
    pub(super) fn reduced(&self, size: (u32, u32)) -> bool {
        let drawn = self.drawn.as_ref();
        self.state == State::Done && drawn.is_some_and(|drawn| drawn.size != size)
    }

    /// Whether a drawing of `size` is to be asked at `now`.
    pub(super) fn due(&mut self, size: (u32, u32), now: Duration) -> bool {
        if self.reduced(size) && now >= self.larger_after {
            // Whether there is room is for the store to see: not at every frame.
            self.larger_after = now + LARGER;
            return true;
        }
        self.state == State::Due
    }
}
