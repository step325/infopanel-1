//! What the Design page remembers that is not part of the program.

use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::Pos2;
use ip_editor::{ItemId, MoveStep, Pointer, SensorKey, Surface};
use ip_model::{DisplayItem, Guid};

use crate::pages::design::list::Followed;
use crate::pages::design::properties::Picks;
use crate::picture::Pictures;

/// The pointer on the canvas.
pub(crate) struct CanvasPointer {
    pub pointer: Pointer,
    /// The profile whose session holds the gesture.
    pub on: Option<Guid>,
    /// Where the pointer was at the last round of the gesture.
    pub last: Option<Pos2>,
}

impl Default for CanvasPointer {
    fn default() -> Self {
        Self {
            pointer: Pointer::new(Surface::Canvas),
            on: None,
            last: None,
        }
    }
}

/// The sensor source whose tree is shown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Source {
    #[default]
    HwInfo,
    Libre,
    Plugins,
}

/// What the search of the list found last, and for what.
pub(crate) struct Found {
    pub query: String,
    /// The top rows there were.
    pub rows: Vec<ItemId>,
    /// Those to show.
    pub shown: Vec<ItemId>,
}

/// The state of the page.
#[derive(Default)]
pub(crate) struct DesignView {
    /// The profile whose session was last prepared since the page was entered.
    pub shown: Option<Guid>,
    pub search: String,
    pub found: Option<Found>,
    /// The selected item the list last scrolled to.
    pub followed: Option<Followed>,
    /// Points of the screen for a pixel of the profile; `None` fits the canvas.
    pub zoom: Option<f32>,
    pub pointer: CanvasPointer,
    /// The step of the arrows and of the drags, the same for every profile.
    pub step: MoveStep,
    pub picture: Pictures,
    /// The items the program was last told of.
    pub published: Option<(Guid, Arc<[DisplayItem]>)>,
    pub source: Source,
    pub connection: Option<i32>,
    pub picked: Option<SensorKey>,
    pub sensor_search: String,
    /// The user asked not to be warned about the glow again.
    pub glow_silenced: bool,
    /// The images picked in the list of a gauge.
    pub images: Picks,
    /// The styles of the families asked for so far.
    pub styles: HashMap<String, Vec<String>>,
}
