//! What the charts remember from one frame to the next.

use std::collections::HashMap;

use ip_eval::ChartMotion;
use ip_model::Guid;

/// The motion of every chart, filed under the profile and the place of its item in the
/// tree. The C# files it under an identifier it gives each item in memory, which the
/// file does not hold: after the list changes, an item here takes over the memory of
/// its place.
#[derive(Default)]
pub(crate) struct ChartMemory {
    motions: HashMap<(Guid, Vec<usize>), ChartMotion>,
}

impl ChartMemory {
    pub(crate) fn motion(&mut self, profile: Guid, place: &[usize]) -> &mut ChartMotion {
        self.motions.entry((profile, place.to_vec())).or_default()
    }
}
