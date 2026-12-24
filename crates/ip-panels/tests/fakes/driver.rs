//! The scripted driver.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::{
    Cadence, ExitBudget, LifecyclePolicy, PanelDescription, PanelDriver, PanelError, PanelSession,
    PanelSettings, RepeatPolicy, RunContext,
};
use ip_transport::{DeviceInfo, FakeClock, TransportError};

use super::Journal;

/// How the fake panel behaves.
#[derive(Clone)]
pub struct Plan {
    pub repeat: RepeatPolicy,
    /// What the driver says about opening it again.
    pub policy: LifecyclePolicy,
    /// Outcomes of the openings, in order; then they succeed.
    pub openings: VecDeque<Result<(), PanelError>>,
    /// Outcomes of the sends, in order; then they succeed.
    pub sends: VecDeque<Result<(), PanelError>>,
    /// Outcomes of the closings, in order; then they succeed.
    pub closings: VecDeque<Result<(), PanelError>>,
    /// Time one send takes.
    pub send_takes: Duration,
    /// How many of the first sends leave the panel wanting the picture again.
    pub unsettled: usize,
}

impl Default for Plan {
    fn default() -> Self {
        Self {
            repeat: RepeatPolicy::Resend,
            policy: LifecyclePolicy::default(),
            openings: VecDeque::new(),
            sends: VecDeque::new(),
            closings: VecDeque::new(),
            send_takes: Duration::ZERO,
            unsettled: 0,
        }
    }
}

pub fn unplugged() -> PanelError {
    PanelError::Transport(TransportError::Disconnected)
}

pub struct FakeDriver {
    journal: Journal,
    policy: LifecyclePolicy,
    openings: VecDeque<Result<(), PanelError>>,
    session: FakeSession,
}

#[derive(Clone)]
struct FakeSession {
    journal: Journal,
    clock: FakeClock,
    description: PanelDescription,
    sends: Arc<Mutex<VecDeque<Result<(), PanelError>>>>,
    closings: Arc<Mutex<VecDeque<Result<(), PanelError>>>>,
    send_takes: Duration,
    jpeg_quality: u8,
    unsettled: usize,
    wants: bool,
}

impl FakeDriver {
    pub fn new(journal: Journal, plan: Plan) -> Self {
        let description = PanelDescription {
            model: "Fake",
            width: 2,
            height: 1,
            format: PixelFormat::Rgb565Le,
            alpha: AlphaType::Opaque,
            repeat: plan.repeat,
            cadence: Cadence {
                send_time_percent: 90,
            },
            max_frame_bytes: None,
            max_fps: 60,
        };
        let session = FakeSession {
            journal: journal.clone(),
            clock: journal.clock.clone(),
            description,
            sends: Arc::new(Mutex::new(plan.sends)),
            closings: Arc::new(Mutex::new(plan.closings)),
            send_takes: plan.send_takes,
            jpeg_quality: 90,
            unsettled: plan.unsettled,
            wants: false,
        };
        Self {
            journal,
            policy: plan.policy,
            openings: plan.openings,
            session,
        }
    }
}

impl PanelDriver for FakeDriver {
    fn recognizes(&self, _info: &DeviceInfo) -> bool {
        true
    }

    fn lifecycle_policy(&self) -> LifecyclePolicy {
        self.policy.clone()
    }

    fn open(
        &mut self,
        settings: PanelSettings,
        _context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        self.journal
            .note(format_args!("open {}", settings.brightness));
        self.openings.pop_front().unwrap_or(Ok(()))?;
        Ok(Box::new(self.session.clone()))
    }
}

impl PanelSession for FakeSession {
    fn description(&self) -> &PanelDescription {
        &self.description
    }

    fn send(&mut self, frame: &Frame, _context: RunContext<'_>) -> Result<(), PanelError> {
        self.journal.note(format_args!("send {}", frame.data()[0]));
        self.clock.advance(self.send_takes);
        self.wants = self.unsettled > 0;
        self.unsettled = self.unsettled.saturating_sub(1);
        self.sends.lock().unwrap().pop_front().unwrap_or(Ok(()))
    }

    fn wants_frame(&self) -> bool {
        self.wants
    }

    fn set_brightness(&mut self, percent: u8, _: RunContext<'_>) -> Result<(), PanelError> {
        self.journal.note(format_args!("brightness {percent}"));
        Ok(())
    }

    fn set_jpeg_quality(&mut self, quality: u8) {
        if quality != self.jpeg_quality {
            self.journal.note(format_args!("quality {quality}"));
            self.jpeg_quality = quality;
        }
    }

    fn close(self: Box<Self>, _budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        self.journal.note("close");
        self.closings.lock().unwrap().pop_front().unwrap_or(Ok(()))
    }
}
