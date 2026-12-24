//! One open screen: handshake, pictures and exit sequence
//! (`TuringPanelUsbDeviceTask.cs:97-283`, `LianLiPanelDeviceTask.cs:165-343`).

use std::sync::Arc;
use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_transport::{Clock, TransportError};

use super::link::Link;
use super::pictures::Pictures;
use super::{DesUsbModel, Family, layers};
use crate::{
    Cadence, ExitBudget, PanelDescription, PanelError, PanelSession, RepeatPolicy, RunContext,
    SharedPreparer,
};

const SYNC: u8 = 10;
const SET_BRIGHTNESS: u8 = 14;
const PUSH_JPEG: u8 = 101;
const PAUSE: Duration = Duration::from_millis(200);

pub(super) struct DesUsbSession {
    link: Link,
    pictures: Arc<Pictures>,
    description: PanelDescription,
}

fn describe(model: &DesUsbModel, family: Family) -> PanelDescription {
    PanelDescription {
        model: model.name,
        width: model.width,
        height: model.height,
        format: PixelFormat::Bgra8888,
        alpha: AlphaType::Premultiplied,
        // The C# draws and sends at every period, changed or not.
        repeat: RepeatPolicy::Resend,
        cadence: Cadence {
            send_time_percent: 100,
        },
        max_frame_bytes: family.picture_limit(),
        max_fps: 60,
    }
}

fn pause(context: RunContext<'_>) -> Result<(), PanelError> {
    let passed = context.wait(PAUSE);
    passed.then_some(()).ok_or(PanelError::Stopped)
}

impl DesUsbSession {
    pub(super) fn new(link: Link, pictures: Pictures, model: &DesUsbModel) -> Self {
        let description = describe(model, link.family);
        Self {
            link,
            pictures: Arc::new(pictures),
            description,
        }
    }

    /// Sync twice, stop, the layers of a Lian Li, brightness, sync. Once begun,
    /// a failure or a stop still ends with the exit sequence.
    pub(super) fn start(
        &mut self,
        brightness: u8,
        model: &DesUsbModel,
        frame_rate: u8,
        context: RunContext<'_>,
    ) -> Result<(), PanelError> {
        if context.stop.is_stopped() {
            return Err(PanelError::Stopped);
        }
        let done = self.handshake(brightness, model, frame_rate, context);
        if done.is_err() {
            // The first failure is the answer, however the farewell goes.
            let _ = self.say_goodbye(context.clock, &context.farewell());
        }
        done
    }

    fn handshake(
        &mut self,
        brightness: u8,
        model: &DesUsbModel,
        frame_rate: u8,
        context: RunContext<'_>,
    ) -> Result<(), PanelError> {
        for _ in 0..2 {
            self.sync(context.clock)?;
            pause(context)?;
        }
        let stop = self.link.family.stop_command();
        self.link.attempt((stop, &[]), context.clock);
        pause(context)?;
        if self.link.family == Family::LianLi {
            layers::prepare(&mut self.link, &self.pictures, model, frame_rate, context)?;
            pause(context)?;
        }
        self.light(brightness, context.clock)?;
        pause(context)
    }

    fn sync(&mut self, clock: &dyn Clock) -> Result<(), PanelError> {
        self.link.exchange((SYNC, &[]), None, clock, None)?;
        Ok(())
    }

    fn require_taken(&self, frame: &Frame) -> Result<(), PanelError> {
        frame.require_size(self.description.width, self.description.height)?;
        let expected = (self.description.format, self.description.alpha);
        match (frame.format(), frame.alpha()) == expected {
            true => Ok(()),
            false => Err(PanelError::Format),
        }
    }

    /// The brightness, whose outcome only the sync after it tells.
    fn light(&mut self, percent: u8, clock: &dyn Clock) -> Result<(), PanelError> {
        let level = [percent.min(100)];
        self.link.attempt((SET_BRIGHTNESS, &level), clock);
        self.sync(clock)
    }

    /// Stops the playback of a Lian Li, then turns the light off.
    fn say_goodbye(
        &mut self,
        clock: &dyn Clock,
        budget: &ExitBudget<'_>,
    ) -> Result<(), PanelError> {
        let family = self.link.family;
        let stop: Option<(u8, &[u8])> =
            (family == Family::LianLi).then(|| (family.stop_command(), &[][..]));
        let mut failure = None;
        for command in stop.into_iter().chain([(SET_BRIGHTNESS, &[0][..])]) {
            match self.link.exchange(command, None, clock, Some(budget)) {
                Ok(_) => {}
                Err(gone @ PanelError::Transport(TransportError::Disconnected)) => {
                    return Err(gone);
                }
                Err(error) => failure = failure.or(Some(error)),
            }
        }
        failure.map_or(Ok(()), Err)
    }
}

impl PanelSession for DesUsbSession {
    fn description(&self) -> &PanelDescription {
        &self.description
    }

    fn prepare(&mut self, frame: &Frame) -> Result<(), PanelError> {
        self.require_taken(frame)?;
        self.pictures.of(frame)?;
        Ok(())
    }

    fn preparer(&self) -> Option<SharedPreparer> {
        Some(self.pictures.clone())
    }

    fn send(&mut self, frame: &Frame, context: RunContext<'_>) -> Result<(), PanelError> {
        self.require_taken(frame)?;
        let picture = self.pictures.of(frame)?;
        self.link.push(PUSH_JPEG, &picture, context)
    }

    fn set_brightness(&mut self, percent: u8, context: RunContext<'_>) -> Result<(), PanelError> {
        self.light(percent, context.clock)?;
        // A stop raised meanwhile is seen by the lifecycle.
        let _ = context.wait(PAUSE);
        Ok(())
    }

    fn set_jpeg_quality(&mut self, quality: u8) {
        self.pictures.change(|saved| *saved = quality);
    }

    fn close(mut self: Box<Self>, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        let clock = budget.clock();
        self.say_goodbye(clock, budget)
    }
}
