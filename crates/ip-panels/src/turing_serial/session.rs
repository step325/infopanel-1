//! One open panel: the first picture whole, then only what changed
//! (`TuringPanelSerialTask.cs:100-207`).

use std::sync::atomic::Ordering;

use ip_frame::{AlphaType, Frame, PixelFormat, changed_rects};
use ip_transport::{Timeout, TransportError};

use super::model::Partials;
use super::screen::Screen;
use super::talk::{Port, Talk};
use crate::{ExitBudget, PanelDescription, PanelError, PanelSession, RunContext};

const DISCARD_TIMEOUT: Timeout = Timeout::from_millis(1000);

pub(super) struct SerialSession {
    pub port: Port,
    pub screen: Box<dyn Screen>,
    pub description: PanelDescription,
    pub partials: Partials,
    /// Whether the buffers are emptied before the port is closed.
    pub discards: bool,
    /// The last picture sent, against which the next one is compared.
    pub shown: Option<Frame>,
    /// Whether the panel took all of it.
    pub settled: bool,
}

impl SerialSession {
    /// Sends what turns `previous` into `frame`; the answer to the last
    /// rectangle decides, as in the C#.
    fn update(
        &mut self,
        previous: &Frame,
        frame: &Frame,
        context: RunContext<'_>,
    ) -> Result<bool, PanelError> {
        let rects = changed_rects(previous, frame, self.partials.grid)?;
        let mut talk = Talk::running(&mut self.port, context);
        if rects.len() > self.partials.most {
            return self.screen.draw((0, 0), frame, &mut talk);
        }
        let mut settled = true;
        for rect in rects {
            let part = frame.crop(rect)?;
            settled = self.screen.draw((rect.x, rect.y), &part, &mut talk)?;
        }
        Ok(settled)
    }

    fn discard(&mut self, budget: &ExitBudget<'_>) -> Result<(), TransportError> {
        if let Some(timeout) = budget.timeout(DISCARD_TIMEOUT) {
            self.port.transport.discard_input(timeout)?;
            self.port.transport.discard_output(timeout)?;
        }
        Ok(())
    }
}

impl PanelSession for SerialSession {
    fn description(&self) -> &PanelDescription {
        &self.description
    }

    fn send(&mut self, frame: &Frame, context: RunContext<'_>) -> Result<(), PanelError> {
        frame.require_size(self.description.width, self.description.height)?;
        let wanted = (PixelFormat::Bgra8888, AlphaType::Premultiplied);
        if (frame.format(), frame.alpha()) != wanted {
            return Err(PanelError::Format);
        }
        self.settled = match self.shown.take() {
            Some(previous) if self.settled => self.update(&previous, frame, context)?,
            _ => {
                let mut talk = Talk::running(&mut self.port, context);
                self.screen.draw((0, 0), frame, &mut talk)?
            }
        };
        self.shown = Some(frame.clone());
        Ok(())
    }

    fn wants_frame(&self) -> bool {
        self.shown.is_some() && !self.settled
    }

    fn set_brightness(&mut self, percent: u8, context: RunContext<'_>) -> Result<(), PanelError> {
        let mut talk = Talk::running(&mut self.port, context);
        self.screen.light(percent.min(100), &mut talk)
    }

    fn close(mut self: Box<Self>, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        // The panel would take the command for the rest of the message.
        let owed = self.port.owed.load(Ordering::Relaxed);
        if owed > 0 {
            return Err(PanelError::Unfinished(owed));
        }
        let mut talk = Talk::closing(&mut self.port, *budget);
        self.screen.off(&mut talk)?;
        if self.discards {
            self.discard(budget)?;
        }
        Ok(())
    }
}
