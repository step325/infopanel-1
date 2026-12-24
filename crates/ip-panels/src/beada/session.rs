//! One open panel: handshake, pictures and exit sequence
//! (`BeadaPanelDeviceTask.cs:95-308`).

use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_transport::{BulkTransport, OutEndpoint, Timeout, TransportError};

use super::query::query;
use super::{
    BeadaPanelInfo, LINK_OUT, PanelLinkKind, STATUS_OUT, StatusLinkKind, backlight_level,
    format_string, panel_link, status_link,
};
use crate::{
    Cadence, ExitBudget, PanelDescription, PanelError, PanelSession, RepeatPolicy, RunContext, Slot,
};

const WRITE_TIMEOUT: Timeout = Timeout::from_millis(2000);
const AFTER_RESET: Duration = Duration::from_millis(1000);

pub(super) struct BeadaSession {
    bulk: Box<dyn BulkTransport>,
    link_version: u8,
    description: PanelDescription,
    /// Whether the start tag has been sent, so an end is due.
    streaming: bool,
}

/// Write-through panels take the size of their model, the others the size they
/// report (`BeadaPanelDeviceTask.cs:139-150`).
fn describe(info: &BeadaPanelInfo) -> Result<PanelDescription, PanelError> {
    let (width, height) = match write_through(info) {
        true => (info.model.width, info.model.height),
        false => (info.resolution_x.into(), info.resolution_y.into()),
    };
    if width == 0 || height == 0 {
        return Err(PanelError::Handshake("the panel reports no resolution"));
    }
    Ok(PanelDescription {
        model: info.model.name,
        width,
        height,
        format: PixelFormat::Rgb565Le,
        alpha: AlphaType::Opaque,
        // Some firmwares take a slow stream for a stopped one (Linux port).
        repeat: RepeatPolicy::Resend,
        cadence: Cadence {
            send_time_percent: 90,
        },
        max_frame_bytes: None,
        max_fps: 60,
    })
}

fn write_through(info: &BeadaPanelInfo) -> bool {
    matches!(info.platform, 1 | 2)
}

impl BeadaSession {
    /// Reset, wait, backlight, start tag. As in the C#, the outcome of these
    /// writes is not checked: the first picture tells if the panel is there.
    pub(super) fn open(
        mut bulk: Box<dyn BulkTransport>,
        brightness: u8,
        identity: &Slot<BeadaPanelInfo>,
        context: RunContext<'_>,
    ) -> Result<Self, PanelError> {
        let info = query(bulk.as_mut(), WRITE_TIMEOUT)?
            .ok_or(PanelError::Handshake("no description of the panel"))?;
        identity.set(info.clone());
        let description = describe(&info)?;
        let mut session = Self {
            bulk,
            link_version: info.panel_link_version,
            description,
            streaming: false,
        };
        let format = format_string(
            write_through(&info),
            session.description.width,
            session.description.height,
        );
        let start = panel_link(session.tags().0, &format)?;
        if context.stop.is_stopped() {
            return Err(PanelError::Stopped);
        }
        let reset = status_link(StatusLinkKind::PanelLinkReset, &[])?;
        session.try_write(STATUS_OUT, &reset);
        if !context.wait(AFTER_RESET) {
            // The stop is the answer, however the farewell goes.
            let _ = session.say_goodbye(&context.farewell());
            return Err(PanelError::Stopped);
        }
        session.light(brightness)?;
        session.try_write(LINK_OUT, &start);
        session.streaming = true;
        Ok(session)
    }

    /// The tags that start and end a stream on this panel.
    fn tags(&self) -> (PanelLinkKind, PanelLinkKind) {
        use PanelLinkKind::{EndMediaStream, LegacyCommand1, LegacyCommand2, StartMediaStream};
        match self.link_version {
            1 => (LegacyCommand1, LegacyCommand2),
            _ => (StartMediaStream, EndMediaStream),
        }
    }

    fn light(&mut self, percent: u8) -> Result<(), PanelError> {
        let level = backlight_level(self.link_version, percent);
        let message = status_link(StatusLinkKind::SetBacklight, &[level])?;
        self.try_write(STATUS_OUT, &message);
        Ok(())
    }

    fn try_write(&mut self, endpoint: OutEndpoint, data: &[u8]) {
        // Unchecked in the C# too.
        let _ = self.bulk.write(endpoint, data, WRITE_TIMEOUT);
    }

    /// Backlight off (the raw 0, not the curve of version 1), then, if a stream
    /// was started, a black picture and its end.
    fn say_goodbye(&mut self, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        let off = status_link(StatusLinkKind::SetBacklight, &[0])?;
        let mut steps = vec![(STATUS_OUT, off)];
        if self.streaming {
            let (width, height) = (self.description.width, self.description.height);
            let black = Frame::black(width, height, PixelFormat::Rgb565Le)?;
            steps.push((LINK_OUT, black.into_data()));
            steps.push((LINK_OUT, panel_link(self.tags().1, "")?.to_vec()));
        }
        let mut failure = None;
        for (endpoint, data) in steps {
            let Some(timeout) = budget.timeout(WRITE_TIMEOUT) else {
                let spent = TransportError::Timeout { transferred: 0 };
                failure = failure.or(Some(spent));
                break;
            };
            match self.bulk.write(endpoint, &data, timeout) {
                Ok(()) => {}
                Err(TransportError::Disconnected) => {
                    return Err(TransportError::Disconnected.into());
                }
                Err(error) => failure = failure.or(Some(error)),
            }
        }
        failure.map_or(Ok(()), |error| Err(error.into()))
    }
}

impl PanelSession for BeadaSession {
    fn description(&self) -> &PanelDescription {
        &self.description
    }

    fn send(&mut self, frame: &Frame, _context: RunContext<'_>) -> Result<(), PanelError> {
        frame.require_size(self.description.width, self.description.height)?;
        if (frame.format(), frame.alpha()) != (PixelFormat::Rgb565Le, AlphaType::Opaque) {
            return Err(PanelError::Format);
        }
        self.bulk.write(LINK_OUT, frame.data(), WRITE_TIMEOUT)?;
        Ok(())
    }

    fn set_brightness(&mut self, percent: u8, _: RunContext<'_>) -> Result<(), PanelError> {
        self.light(percent)
    }

    fn close(mut self: Box<Self>, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        self.say_goodbye(budget)
    }
}
