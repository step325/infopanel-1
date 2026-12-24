//! The choices of the user that a Thermalright panel takes while it runs.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::MaskOverlays;
use super::picture::Look;

#[derive(Debug)]
struct Chosen {
    mask: Option<MaskOverlays>,
    flicker_fix: bool,
    /// Rows of the open panel and those the flicker fix leaves, if offered.
    rows: Option<(u32, Option<u32>)>,
    /// Counts the changes of the mask and of the Flicker Fix.
    revision: u64,
}

/// The display mask and the Flicker Fix of one panel, changeable while it runs:
/// the C# reads both at every picture (`TDT:170`, `:178`). The next picture has
/// them.
#[derive(Debug, Clone)]
pub struct PictureOptions(Arc<Mutex<Chosen>>);

impl PictureOptions {
    pub(super) fn new(mask: Option<MaskOverlays>, flicker_fix: bool) -> Self {
        let chosen = Chosen {
            mask,
            flicker_fix,
            rows: None,
            revision: 0,
        };
        Self(Arc::new(Mutex::new(chosen)))
    }

    fn chosen(&self) -> MutexGuard<'_, Chosen> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The overlays of the mask chosen, or none.
    pub fn set_mask(&self, mask: Option<MaskOverlays>) {
        let mut chosen = self.chosen();
        if chosen.mask != mask {
            chosen.mask = mask;
            chosen.revision += 1;
        }
    }

    /// `FlickerFix`: the 9.16" LY panels get 462 rows instead of 480.
    pub fn set_flicker_fix(&self, on: bool) {
        let mut chosen = self.chosen();
        if chosen.flicker_fix != on {
            chosen.flicker_fix = on;
            chosen.revision += 1;
        }
    }

    /// Changes when a choice does.
    pub(super) fn revision(&self) -> u64 {
        self.chosen().revision
    }

    /// Rows to show to the user (`DisplayHeight` of the C#): those of the
    /// frames, less what the Flicker Fix cuts. None before the first opening.
    #[must_use]
    pub fn shown_height(&self) -> Option<u32> {
        let chosen = self.chosen();
        let (rows, cut) = chosen.rows?;
        Some(cut.filter(|_| chosen.flicker_fix).unwrap_or(rows))
    }

    pub(super) fn opened(&self, rows: u32, cut: Option<u32>) {
        self.chosen().rows = Some((rows, cut));
    }

    /// Puts the choices of now in `look`.
    pub(super) fn apply(&self, look: &mut Look) {
        let chosen = self.chosen();
        look.mask.clone_from(&chosen.mask);
        look.flicker_fix = chosen.flicker_fix;
    }
}
