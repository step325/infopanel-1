//! What the application gives to a running panel and hears from it.

use std::sync::Arc;
use std::time::Duration;

use ip_frame::{Frame, Rotation};

use crate::{FramePlan, PanelDescription, PanelError, SharedPreparer};

/// The settings that can change while a panel runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelSettings {
    /// Brightness in percent; above 100 counts as 100.
    pub brightness: u8,
    /// Turn applied while rendering.
    pub rotation: Rotation,
    /// Wanted frames per second.
    pub target_fps: u32,
    /// Quality of the JPEG, for the panels fed with it.
    pub jpeg_quality: u8,
}

impl Default for PanelSettings {
    /// The defaults of the C# program.
    fn default() -> Self {
        Self {
            brightness: 100,
            rotation: Rotation::None,
            target_fps: 15,
            jpeg_quality: 90,
        }
    }
}

impl PanelSettings {
    /// The defaults at another brightness.
    #[must_use]
    pub fn with_brightness(brightness: u8) -> Self {
        Self {
            brightness,
            ..Self::default()
        }
    }
}

/// The pictures and settings of one panel.
pub trait PanelFeed: Send {
    /// Told at every opening how frames can be prepared ahead. A feed that draws
    /// on another thread prepares each frame there before handing it over.
    fn opened(&mut self, _preparer: Option<SharedPreparer>) {}

    /// The settings now; asked before every frame.
    fn settings(&mut self) -> PanelSettings;

    /// The picture to show, or none when there is nothing (no profile). The same
    /// [`Frame`] is returned as long as the content does not change. It may be
    /// rendered here or taken from another thread. An error restarts the panel.
    ///
    /// On none the panels that take a JPEG or raw pixels without keeping them
    /// (Thermalright, Thermaltake, MS9132, serial JPEG) are sent black, so a feed
    /// still drawing the next picture returns the last one, not none.
    fn frame(&mut self, plan: &FramePlan) -> Result<Option<Arc<Frame>>, String>;
}

/// Something that happened to a panel.
#[derive(Debug)]
pub enum PanelEvent<'a> {
    /// The panel is open and takes frames.
    Opened(&'a PanelDescription),
    /// A frame left. For the panels spared unchanged pictures (the serial ones)
    /// every turn of the loop says it, written or not, as in the C#.
    Sent {
        /// Frames per second.
        fps: u32,
        /// Mean time of a send; for the serial panels, of a whole turn.
        frame_time: Duration,
    },
    /// A picture was not sent, too large for the panel or not encoded; the panel
    /// stays open. Said once while the encoder keeps failing.
    Dropped(&'a PanelError),
    /// The panel failed; it will be opened again.
    Failed(&'a PanelError),
    /// The panel has been closed.
    Closed,
}

/// Hears about one panel.
pub trait PanelObserver: Send {
    /// Takes note of an event.
    fn event(&mut self, event: PanelEvent<'_>);
}
