//! A made up desktop, frame source and listener, and an engine built on them.

#![allow(dead_code, clippy::unwrap_used)]

mod desktop;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_model::{Guid, Profile, TargetWindow};
use ip_overlay::{
    Button, Engine, FrameSource, Listener, Modifiers, OverlayEvent, Point, PointerAction,
    PointerInput, Response, SourceFrame,
};

#[allow(unused_imports)]
pub use desktop::{Call, FakeDesktop, monitor, rect};

pub const MAIN: &str = r"\\.\DISPLAY1";
pub const SIDE: &str = r"\\.\DISPLAY2";

/// What the listener heard, and whether it takes the presses of the left button.
#[derive(Clone, Default)]
pub struct Heard {
    events: Arc<Mutex<Vec<(Guid, OverlayEvent)>>>,
    consume: Arc<Mutex<bool>>,
    asked_to_close: Arc<Mutex<u32>>,
}

impl Heard {
    pub fn consume(&self) {
        *self.consume.lock().unwrap() = true;
    }

    /// How many times the windows were asked to close from outside.
    pub fn asked_to_close(&self) -> u32 {
        *self.asked_to_close.lock().unwrap()
    }

    /// The events since the last call.
    pub fn take(&self) -> Vec<OverlayEvent> {
        let events = std::mem::take(&mut *self.events.lock().unwrap());
        events.into_iter().map(|(_, event)| event).collect()
    }
}

impl Listener for Heard {
    fn event(&mut self, profile: Guid, event: &OverlayEvent) -> Response {
        self.events.lock().unwrap().push((profile, event.clone()));
        match *self.consume.lock().unwrap() {
            true => Response::Consumed,
            false => Response::Pass,
        }
    }

    fn close_requested(&mut self) {
        *self.asked_to_close.lock().unwrap() += 1;
    }
}

/// The source of one window; the test publishes into it.
#[derive(Clone, Default)]
pub struct Frames(Arc<Mutex<Option<SourceFrame>>>);

impl Frames {
    /// A frame whose first pixel is `number` in every channel.
    pub fn publish(&self, number: u64) {
        let data = vec![number as u8; 16];
        let frame = Frame::new(2, 2, PixelFormat::Bgra8888, AlphaType::Premultiplied, data);
        let frame = Arc::new(frame.unwrap());
        *self.0.lock().unwrap() = Some(SourceFrame { number, frame });
    }
}

impl FrameSource for Frames {
    fn poll(&mut self, _now: Duration) -> Option<SourceFrame> {
        self.0.lock().unwrap().clone()
    }
}

pub struct Rig {
    pub engine: Engine<FakeDesktop>,
    pub heard: Heard,
    pub frames: Frames,
}

/// Two monitors: 1920x1080 at 0,0 and 1280x1024 to its right.
pub fn rig() -> Rig {
    let heard = Heard::default();
    let engine = Engine::new(FakeDesktop::new(), Box::new(heard.clone()));
    Rig {
        engine,
        heard,
        frames: Frames::default(),
    }
}

pub fn id(number: u8) -> Guid {
    Guid::from_bytes([number; 16])
}

/// A 300x150 profile at 100,200 of the side monitor, which starts at 1920,0.
pub fn profile() -> Profile {
    Profile {
        guid: id(1),
        width: 300,
        height: 150,
        window_x: 100,
        window_y: 200,
        target_window: Some(TargetWindow {
            x: 1920,
            y: 0,
            width: 1280,
            height: 1024,
            device_name: Some(SIDE.to_owned()),
            ..TargetWindow::default()
        }),
        ..Profile::default()
    }
}

impl Rig {
    pub fn open(&mut self, profile: &Profile) {
        self.engine
            .open(profile.clone(), Box::new(self.frames.clone()));
    }

    /// Opens the profile with a first frame on screen, and forgets the calls made.
    pub fn open_drawn(&mut self, profile: &Profile) {
        self.open(profile);
        self.frames.publish(1);
        self.engine.tick(Duration::ZERO);
        self.calls();
        self.heard.take();
    }

    pub fn calls(&mut self) -> Vec<Call> {
        std::mem::take(&mut self.engine.desktop().calls)
    }

    pub fn pointer(&mut self, action: PointerAction, x: i32, y: i32, millis: u64) {
        let input = PointerInput {
            action,
            screen: Point { x, y },
            modifiers: Modifiers::default(),
        };
        let now = Duration::from_millis(millis);
        self.engine.pointer(id(1), input, now);
    }

    pub fn press(&mut self, x: i32, y: i32) {
        self.pointer(PointerAction::Down(Button::Left), x, y, 0);
    }

    pub fn move_to(&mut self, x: i32, y: i32, millis: u64) {
        self.pointer(PointerAction::Move, x, y, millis);
    }

    pub fn release(&mut self, x: i32, y: i32, millis: u64) {
        self.pointer(PointerAction::Up(Button::Left), x, y, millis);
    }
}
