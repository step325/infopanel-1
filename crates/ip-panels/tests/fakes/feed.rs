//! The scripted picture source and the observer that writes the journal.

use std::collections::VecDeque;
use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat, Rotation};
use ip_panels::{FramePlan, PanelEvent, PanelFeed, PanelObserver, PanelSettings};
use ip_transport::StopSignal;

use super::Journal;

/// A frame of the fake panel filled with `value`.
pub fn picture(value: u8) -> Arc<Frame> {
    let data = vec![value; 4];
    Arc::new(Frame::new(2, 1, PixelFormat::Rgb565Le, AlphaType::Opaque, data).unwrap())
}

/// One answer of the source.
pub enum Step {
    Show(Arc<Frame>),
    Nothing,
    Fail,
    Panic,
    /// Changes the live settings, seen from the next tick, and shows nothing.
    Brightness(u8),
    Quality(u8),
    Rotate(Rotation),
}

pub struct ScriptFeed {
    journal: Journal,
    stop: StopSignal,
    steps: VecDeque<Step>,
    settings: PanelSettings,
    rotation: Rotation,
}

impl ScriptFeed {
    pub fn new(journal: Journal, stop: StopSignal, steps: Vec<Step>) -> Self {
        Self {
            journal,
            stop,
            steps: steps.into(),
            settings: PanelSettings::default(),
            rotation: Rotation::None,
        }
    }
}

impl ScriptFeed {
    /// The whole saved settings.
    pub fn saved(mut self, settings: PanelSettings) -> Self {
        self.settings = settings;
        self
    }

    /// The brightness saved in the settings.
    pub fn saved_brightness(mut self, level: u8) -> Self {
        self.settings.brightness = level;
        self
    }
}

impl PanelFeed for ScriptFeed {
    fn settings(&mut self) -> PanelSettings {
        self.settings
    }

    fn frame(&mut self, plan: &FramePlan) -> Result<Option<Arc<Frame>>, String> {
        if plan.rotation != self.rotation {
            self.rotation = plan.rotation;
            self.journal.note(format_args!("plan {:?}", plan.rotation));
        }
        match self.steps.pop_front() {
            Some(Step::Show(frame)) => return Ok(Some(frame)),
            Some(Step::Nothing) => {}
            Some(Step::Fail) => return Err("broken profile".to_owned()),
            Some(Step::Panic) => panic!("broken renderer"),
            Some(Step::Brightness(level)) => self.settings.brightness = level,
            Some(Step::Quality(quality)) => self.settings.jpeg_quality = quality,
            Some(Step::Rotate(rotation)) => self.settings.rotation = rotation,
            None => self.stop.stop(),
        }
        Ok(None)
    }
}

impl PanelObserver for Journal {
    fn event(&mut self, event: PanelEvent<'_>) {
        match event {
            PanelEvent::Failed(error) => self.note(format_args!("failed {error}")),
            PanelEvent::Dropped(error) => self.note(format_args!("dropped {error}")),
            _ => {}
        }
    }
}
