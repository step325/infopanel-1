//! The pictures that hide the camera hole of the 6.67" panels
//! (`Resources/Overlays/`), decoded the first time one is chosen.

use std::cell::OnceCell;
use std::sync::Arc;

use ip_model::DisplayMask;
use ip_panels::thermalright::MaskOverlays;
use ip_render::{RenderError, decode_picture};

macro_rules! overlays {
    ($side:literal) => {
        [
            include_bytes!(concat!(
                "../../assets/overlays/mask_rounded_",
                $side,
                "_0.png"
            )),
            include_bytes!(concat!(
                "../../assets/overlays/mask_rounded_",
                $side,
                "_90.png"
            )),
            include_bytes!(concat!(
                "../../assets/overlays/mask_rounded_",
                $side,
                "_180.png"
            )),
            include_bytes!(concat!(
                "../../assets/overlays/mask_rounded_",
                $side,
                "_270.png"
            )),
        ]
    };
}

const LEFT: [&[u8]; 4] = overlays!("left");
const ALL: [&[u8]; 4] = overlays!("all");

fn decoded(files: [&[u8]; 4]) -> Result<MaskOverlays, RenderError> {
    let [a, b, c, d] = files;
    let picture = |bytes| decode_picture(bytes).map(Arc::new);
    Ok(MaskOverlays([
        picture(a)?,
        picture(b)?,
        picture(c)?,
        picture(d)?,
    ]))
}

/// The same frames for every panel, so that a choice not changed is seen as such.
#[derive(Default)]
pub(super) struct Masks {
    left: OnceCell<Option<MaskOverlays>>,
    all: OnceCell<Option<MaskOverlays>>,
}

impl Masks {
    /// The overlays of a mask; none for no mask.
    pub(super) fn of(&self, mask: &DisplayMask) -> Option<MaskOverlays> {
        let (kept, files) = match mask {
            DisplayMask::RoundedLeft => (&self.left, LEFT),
            DisplayMask::RoundedAll => (&self.all, ALL),
            _ => return None,
        };
        // The files are part of the program: a test decodes them all.
        kept.get_or_init(|| decoded(files).ok()).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 06-21, CFG-18: each mask has its picture for the four rotations, once.
    #[test]
    fn every_mask_has_a_picture_for_each_rotation() {
        let masks = Masks::default();
        assert!(masks.of(&DisplayMask::None).is_none());
        for mask in [DisplayMask::RoundedLeft, DisplayMask::RoundedAll] {
            let found = masks.of(&mask).map(|overlays| overlays.0);
            let Some([flat, turned, half, back]) = found else {
                panic!("{mask:?} is not decoded");
            };
            assert_eq!((flat.width(), flat.height()), (1600, 720));
            assert_eq!((turned.width(), turned.height()), (720, 1600));
            assert_eq!((half.width(), half.height()), (1600, 720));
            assert_eq!((back.width(), back.height()), (720, 1600));
            assert_eq!(masks.of(&mask), masks.of(&mask));
        }
    }
}
