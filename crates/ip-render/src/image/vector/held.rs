//! What a `Vector` holds in memory, and what of it can go.

use std::time::Duration;

use super::{LIFE, Rendition, Slot, State, Vector};

impl Vector {
    /// The bytes of the drawings held and of those set aside.
    pub(crate) fn held(&self) -> usize {
        let of = |slot: &Slot| {
            let drawn = slot.drawn.as_ref().map_or(0, Rendition::bytes);
            match slot.state {
                State::Asked { reserved, .. } => drawn + reserved,
                _ => drawn,
            }
        };
        self.sizes.values().map(of).sum()
    }

    /// The bytes of the drawing held for `size`.
    pub(crate) fn drawn_bytes(&self, size: (u32, u32)) -> usize {
        let drawn = self.sizes.get(&size).and_then(|slot| slot.drawn.as_ref());
        drawn.map_or(0, Rendition::bytes)
    }

    /// The bytes of the drawing that the one asked under `ticket` is to replace.
    pub(crate) fn waited_bytes(&self, ticket: u64) -> usize {
        let mine =
            |slot: &&Slot| matches!(slot.state, State::Asked { ticket: t, .. } if t == ticket);
        let drawn = self.sizes.values().find(mine);
        let drawn = drawn.and_then(|slot| slot.drawn.as_ref());
        drawn.map_or(0, Rendition::bytes)
    }

    /// The drawings that can make room, with when each was last shown and its bytes:
    /// those not shown since `before` and not being drawn again.
    pub(crate) fn idle(
        &self,
        before: Duration,
    ) -> impl Iterator<Item = (Duration, (u32, u32), usize)> {
        let idle = self.sizes.iter().filter(move |(_, slot)| {
            let resting = !matches!(slot.state, State::Asked { .. });
            slot.drawn.is_some() && resting && slot.used <= before
        });
        idle.map(|(&size, slot)| {
            let bytes = slot.drawn.as_ref().map_or(0, Rendition::bytes);
            (slot.used, size, bytes)
        })
    }

    pub(crate) fn drop_drawing(&mut self, size: (u32, u32)) {
        if let Some(slot) = self.sizes.get_mut(&size) {
            slot.drawn = None;
            // What the helper would not draw is still not to be asked.
            if slot.state != State::Failed {
                self.sizes.remove(&size);
            }
        }
    }

    /// Drops the sizes nobody has shown for a while, but never those the picture was
    /// shown at last: an element that comes back to it finds it as it left it. A
    /// `persistent` picture, as those of a gauge, keeps them all.
    pub(crate) fn sweep(&mut self, now: Duration, persistent: bool) {
        if persistent {
            return;
        }
        let Some(last) = self.sizes.values().map(|slot| slot.used).max() else {
            return;
        };
        self.sizes.retain(|_, slot| {
            let kept = matches!(slot.state, State::Asked { .. } | State::Failed);
            kept || slot.used == last || now.saturating_sub(slot.used) < LIFE
        });
    }
}
