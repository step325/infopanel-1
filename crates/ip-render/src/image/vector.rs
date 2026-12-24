//! An SVG as the renderer holds it: its file, its natural size and what the helper has
//! drawn of it at the sizes elements show it at. Nothing here reads or draws an SVG.
//!
//! How many bytes all of them may hold is for the store to say (`store/budget.rs`).

mod held;
mod rendition;
mod slot;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use ip_svg::Picture;

pub(crate) use rendition::{Rendition, bytes_of};
use slot::{Slot, State};

/// The most drawings of one SVG on their way at once.
const ON_THE_WAY: usize = 4;
/// After this many drawings the helper refused or fell on, with none drawn between them,
/// no more of the file are asked.
const REFUSALS: u8 = 3;
/// After a drawing that may pass nothing is asked for this long, then twice as long at
/// each one in a row, up to sixty-four times.
const RETRY: Duration = Duration::from_secs(10);
/// A size nobody draws is dropped after this long, as the resized frames are.
const LIFE: Duration = Duration::from_secs(5);

/// How long nothing is asked after `passed` failures in a row that may pass.
pub(crate) fn pause(passed: u8) -> Duration {
    RETRY * (1 << passed.min(6))
}

/// A loaded SVG.
pub(crate) struct Vector {
    file: Arc<[u8]>,
    natural: (i32, i32),
    sizes: HashMap<(u32, u32), Slot>,
    refused: u8,
    /// Drawings in a row that did not come for reasons that may pass.
    passed: u8,
    /// Nothing is asked before this.
    not_before: Duration,
}

impl Vector {
    pub(crate) fn new(file: Arc<[u8]>, natural: (i32, i32)) -> Self {
        Self {
            file,
            natural,
            sizes: HashMap::new(),
            refused: 0,
            passed: 0,
            not_before: Duration::ZERO,
        }
    }

    pub(crate) fn size(&self) -> (i32, i32) {
        self.natural
    }

    pub(crate) fn file(&self) -> Arc<[u8]> {
        self.file.clone()
    }

    fn on_the_way(&self) -> usize {
        let asked = |slot: &&Slot| matches!(slot.state, State::Asked { .. });
        self.sizes.values().filter(asked).count()
    }

    /// Whether something is still to arrive.
    pub(crate) fn waiting(&self) -> bool {
        self.on_the_way() > 0
    }

    /// Notes that `size` is shown at `now`: whether a drawing of it is to be asked.
    pub(crate) fn want(&mut self, size: (u32, u32), now: Duration) -> bool {
        let slot = self.sizes.get_mut(&size);
        let due = slot.is_none_or(|slot| {
            slot.used = now;
            slot.due(size, now)
        });
        // A picture without a natural size has nothing to show at any.
        let empty = ip_svg::fit(self.natural.0, self.natural.1) == (0, 0);
        let may = !empty && self.refused < REFUSALS && now >= self.not_before;
        due && may && self.on_the_way() < ON_THE_WAY
    }

    /// The drawing of `size` is on its way.
    pub(crate) fn asked(&mut self, size: (u32, u32), ticket: u64, reserved: usize, now: Duration) {
        let slot = self.sizes.entry(size).or_insert_with(|| Slot::new(now));
        slot.ask(ticket, reserved, now);
    }

    /// See [`Slot::reduced`].
    pub(crate) fn reduced(&self, size: (u32, u32)) -> bool {
        self.sizes.get(&size).is_some_and(|slot| slot.reduced(size))
    }

    fn waited(&mut self, ticket: u64) -> Option<&mut Slot> {
        let mine =
            |slot: &&mut Slot| matches!(slot.state, State::Asked { ticket: t, .. } if t == ticket);
        self.sizes.values_mut().find(mine)
    }

    /// The bytes set aside for `ticket`, or `None` when it is not waited for.
    pub(crate) fn reserved(&mut self, ticket: u64) -> Option<usize> {
        match self.waited(ticket)?.state {
            State::Asked { reserved, .. } => Some(reserved),
            _ => None,
        }
    }

    /// Takes the drawing asked under `ticket`, which has `room` bytes to go into.
    pub(crate) fn accept(
        &mut self,
        ticket: u64,
        picture: &Picture,
        room: usize,
    ) -> Result<(), String> {
        let drawn = Rendition::new(picture, room)?;
        if let Some(slot) = self.waited(ticket) {
            // Of the file as it was: shown, and then asked of the new one.
            slot.state = if slot.stale() {
                State::Due
            } else {
                State::Done
            };
            slot.drawn = Some(drawn);
            (self.refused, self.passed) = (0, 0);
            self.not_before = Duration::ZERO;
        }
        Ok(())
    }

    /// The drawing asked under `ticket` did not come. What is shown stays.
    pub(crate) fn fail(&mut self, ticket: u64, may_pass: bool, now: Duration) {
        let Some(slot) = self.waited(ticket) else {
            return;
        };
        // What became of the file as it was says nothing of the new one.
        if slot.stale() {
            slot.state = State::Due;
            return;
        }
        slot.state = if may_pass { State::Due } else { State::Failed };
        if may_pass {
            self.not_before = now + pause(self.passed);
            self.passed = self.passed.saturating_add(1);
        } else {
            self.refused = self.refused.saturating_add(1);
        }
    }

    /// What to show in a box of `size`: its own drawing, or else the smallest one that
    /// covers it, or else the largest.
    pub(crate) fn shown(&mut self, size: (u32, u32), now: Duration) -> Option<&Rendition> {
        let area = |of: (u32, u32)| u64::from(of.0) * u64::from(of.1);
        let drawn = self.sizes.iter().filter(|(_, slot)| slot.drawn.is_some());
        let best = drawn.min_by_key(|&(&other, _)| {
            let covers = other.0 >= size.0 && other.1 >= size.1;
            match (other == size, covers) {
                (true, _) => (0, 0),
                (false, true) => (1, area(other)),
                (false, false) => (2, u64::MAX - area(other)),
            }
        });
        let best = best.map(|(&size, _)| size)?;
        let slot = self.sizes.get_mut(&best)?;
        slot.used = now;
        slot.drawn.as_ref()
    }

    /// Keeps showing the sizes of `older`, the file as it was, until each is drawn anew.
    /// The drawings on their way are still waited for: a file replaced sooner than it
    /// is drawn would otherwise never be shown.
    pub(crate) fn adopt(&mut self, older: &mut Self) {
        self.sizes = std::mem::take(&mut older.sizes);
        for slot in self.sizes.values_mut() {
            match &mut slot.state {
                State::Asked { stale, .. } => *stale = true,
                state => *state = State::Due,
            }
        }
    }
}

#[cfg(test)]
mod tests;
