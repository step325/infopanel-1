//! One open bridge.

use std::time::Duration;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_transport::{BulkTransport, OutEndpoint};

use super::control::{Control, HID_TIMEOUT};
use super::picture::{CHUNK, message};
use super::tables::{POWER_OFF, delay};
use super::video::Video;
use super::{Mode, Ms9132Kind, Ms9132Startup, Ms9132Variant};
use crate::claims::Claim;
use crate::message::send_message;
use crate::{
    Cadence, ExitBudget, PanelDescription, PanelError, PanelSession, RepeatPolicy, RunContext,
};

pub(super) struct Ms9132Session {
    /// Both channels are declared before the claim: they close before the
    /// bridge is freed.
    pub bulk: Box<dyn BulkTransport>,
    pub control: Control,
    pub endpoint: OutEndpoint,
    pub kind: Ms9132Kind,
    pub variant: Ms9132Variant,
    pub description: PanelDescription,
    pub brightness: u8,
    pub video: Video,
    /// The first failure: nothing more is written.
    pub broken: Option<PanelError>,
    pub _claims: Vec<Claim>,
}

pub(super) fn describe(kind: Ms9132Kind, mode: Mode) -> PanelDescription {
    PanelDescription {
        model: kind.name(),
        width: mode.width,
        height: mode.height,
        format: PixelFormat::Rgba8888,
        alpha: AlphaType::Opaque,
        // Both C# loops send at every period, changed or not.
        repeat: RepeatPolicy::Resend,
        cadence: Cadence {
            send_time_percent: 0,
        },
        max_frame_bytes: None,
        max_fps: kind.max_fps(),
    }
}

impl Ms9132Session {
    fn transfer(&mut self, data: &[u8], context: RunContext<'_>) -> Result<(), PanelError> {
        let chunks: Vec<&[u8]> = data.chunks(CHUNK).collect();
        let (bulk, endpoint) = (&mut self.bulk, self.endpoint);
        let timeout = self.kind.write_timeout();
        let sent = send_message(&chunks, timeout, context, |chunk, timeout| {
            bulk.write(endpoint, chunk, timeout)
        });
        if sent.is_err() {
            // The reset of the pipe of the C# (`MSD:410-413`). It carries no
            // data, and a failure of it changes nothing.
            let _ = self.bulk.clear_halt(endpoint.into(), timeout);
        }
        sent?;
        self.video.after_picture(&mut self.control, context.clock)?;
        Ok(())
    }

    /// `A6 07 00`, within what is left of `budget`.
    fn power_off(&mut self, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        let Some(timeout) = budget.timeout(HID_TIMEOUT) else {
            return Ok(());
        };
        if self.variant.startup_of(self.kind) == Ms9132Startup::Linux {
            self.control.set(&POWER_OFF, timeout)?;
            return Ok(());
        }
        self.control.exchange(&POWER_OFF, timeout)?;
        let wait = delay(self.kind, &POWER_OFF);
        budget.clock().sleep(Duration::from_millis(wait));
        Ok(())
    }
}

impl PanelSession for Ms9132Session {
    fn description(&self) -> &PanelDescription {
        &self.description
    }

    fn send(&mut self, frame: &Frame, context: RunContext<'_>) -> Result<(), PanelError> {
        if let Some(error) = &self.broken {
            return Err(error.clone());
        }
        self.description.require_taken(frame)?;
        let data = message(frame, self.kind, self.variant.pixels, self.brightness)?;
        let sent = self.transfer(&data, context);
        self.broken = sent.clone().err();
        sent
    }

    fn blank_when_empty(&self) -> bool {
        true
    }

    fn set_brightness(&mut self, percent: u8, _: RunContext<'_>) -> Result<(), PanelError> {
        // Software only.
        self.brightness = percent.min(100);
        Ok(())
    }

    fn close(mut self: Box<Self>, budget: &ExitBudget<'_>) -> Result<(), PanelError> {
        // After a failure the DS339 stays powered, so that the retries do not
        // make it flash (`JonsboPanelDeviceTask.cs:359-361`). The VMAX has no
        // power off at all.
        if self.broken.is_some() || self.kind == Ms9132Kind::Vmax46 {
            return Ok(());
        }
        self.power_off(budget)
    }
}
