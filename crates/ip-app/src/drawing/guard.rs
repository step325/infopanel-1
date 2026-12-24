//! A panic while a profile is drawn costs that frame, not the drawing of the others, and
//! is told. A profile that keeps panicking is given up: its window stays as it was.

use std::collections::HashMap;
use std::panic::{self, AssertUnwindSafe};

use ip_model::Guid;

/// Panics of one profile before it is no longer drawn.
const TRIES: u32 = 3;

/// How often each profile has panicked.
#[derive(Default)]
pub(super) struct Panics(HashMap<Guid, u32>);

impl Panics {
    /// Draws a profile with `draw`, unless it was given up. After a panic it gives what
    /// to tell, and what `draw` changed is not to be trusted.
    pub(super) fn guard(&mut self, profile: Guid, draw: impl FnOnce()) -> Option<String> {
        let count = self.0.get(&profile).copied().unwrap_or(0);
        if count >= TRIES {
            return None;
        }
        let failure = panic::catch_unwind(AssertUnwindSafe(draw)).err()?;
        let count = count + 1;
        self.0.insert(profile, count);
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

    use ip_model::Guid;

    use super::{Panics, TRIES};

    #[test]
    fn a_panic_is_told_and_after_a_few_the_profile_is_no_longer_drawn() {
        let (bad, good) = (Guid::from_bytes([1; 16]), Guid::from_bytes([2; 16]));
        let mut panics = Panics::default();
        let mut drawn = 0;
        for _ in 0..TRIES {
            let told = panics.guard(bad, || {
                drawn += 1;
                panic!("boom");
            });
            assert!(told.is_some_and(|told| told.contains("boom")));
        }
        assert_eq!(panics.guard(bad, || drawn += 1), None);
        assert_eq!(drawn, TRIES);
        assert_eq!(panics.guard(good, || drawn += 1), None);
        assert_eq!(drawn, TRIES + 1);
    }
}
