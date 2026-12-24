//! A panic while a profile is drawn costs that frame, not the drawing of the others, and
//! is told. A profile that panics at every try is given up, its window staying as it
//! was, until something of it changes.

use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;

use ip_model::Guid;

/// Panics in a row of one profile before it is no longer drawn.
const TRIES: u32 = 3;

/// The panics in a row of each profile, and what it was drawn from then.
pub(super) struct Panics<T>(HashMap<Guid, (Arc<T>, u32)>);

impl<T> Default for Panics<T> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl<T> Panics<T> {
    /// Draws a profile with `draw` from `scene`, unless that was given up. After a panic
    /// it gives what to tell, and what `draw` changed is not to be trusted.
    pub(super) fn guard(
        &mut self,
        profile: Guid,
        scene: &Arc<T>,
        draw: impl FnOnce(),
    ) -> Option<String> {
        let held = self.0.get(&profile);
        let held = held.filter(|(of, _)| Arc::ptr_eq(of, scene));
        let count = held.map_or(0, |&(_, count)| count);
        if count >= TRIES {
            return None;
        }
        let Err(failure) = panic::catch_unwind(AssertUnwindSafe(draw)) else {
            self.0.remove(&profile);
            return None;
        };
        let count = count + 1;
        self.0.insert(profile, (Arc::clone(scene), count));
        let said = failure.downcast_ref::<&str>().copied();
        let said = said.or_else(|| failure.downcast_ref::<String>().map(String::as_str));
        let next = if count < TRIES {
            "tried again"
        } else {
            "given up, its window stays as it is"
        };
        let said = said.unwrap_or("no message");
        Some(format!(
            "drawing failed ({count} of {TRIES}), {next}: {said}"
        ))
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::panic)]

    use std::sync::Arc;

    use ip_model::Guid;

    use super::{Panics, TRIES};

    #[test]
    fn a_panic_is_told_and_after_a_few_the_profile_is_no_longer_drawn() {
        let (bad, good) = (Guid::from_bytes([1; 16]), Guid::from_bytes([2; 16]));
        let scene = Arc::new(());
        let mut panics = Panics::default();
        let mut drawn = 0;
        for _ in 0..TRIES {
            let told = panics.guard(bad, &scene, || {
                drawn += 1;
                panic!("boom");
            });
            assert!(told.is_some_and(|told| told.contains("boom")));
        }
        assert_eq!(panics.guard(bad, &scene, || drawn += 1), None);
        assert_eq!(drawn, TRIES);
        assert_eq!(panics.guard(good, &scene, || drawn += 1), None);
        assert_eq!(drawn, TRIES + 1);
    }

    #[test]
    fn only_panics_in_a_row_count() {
        let profile = Guid::from_bytes([1; 16]);
        let scene = Arc::new(());
        let mut panics = Panics::default();
        let mut drawn = 0;
        for _ in 0..2 * TRIES {
            panics.guard(profile, &scene, || panic!("boom"));
            panics.guard(profile, &scene, || drawn += 1);
        }
        assert_eq!(drawn, 2 * TRIES);
    }

    #[test]
    fn a_profile_given_up_is_drawn_again_from_a_new_scene() {
        let profile = Guid::from_bytes([1; 16]);
        let (old, new) = (Arc::new(0), Arc::new(0));
        let mut panics = Panics::default();
        for _ in 0..TRIES {
            panics.guard(profile, &old, || panic!("boom"));
        }
        let mut drawn = false;
        let told = panics.guard(profile, &new, || panic!("still"));
        assert!(told.is_some_and(|told| told.contains("(1 of 3)")));
        assert_eq!(panics.guard(profile, &new, || drawn = true), None);
        assert!(drawn);
    }
}
