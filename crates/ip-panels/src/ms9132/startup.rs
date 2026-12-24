//! Playing the startup sequences (`MSD:204-344`, `VD:194-256`). A stop is
//! looked at between reports; a DS339 powered on by then is powered off.

use std::time::Duration;

use super::control::{Control, Data, HID_TIMEOUT};
use super::edid::{BLOCK, EdidInfo, parse_edid};
use super::tables::{self, Report, edid_read};
use super::{Mode, Ms9132Kind, Ms9132Pixels, Ms9132Startup, choose_mode};
use crate::{PanelError, RunContext};

/// From the accepting of pictures to the first one of the DS339.
const FIRST_PICTURE: Duration = Duration::from_millis(400);
const PULSES: u32 = 42;
const PULSE_WAIT: Duration = Duration::from_millis(2);
/// Around the last status read of the VMAX.
const STREAMING_WAIT: Duration = Duration::from_millis(25);

/// What the startup found out.
pub(super) struct Started {
    pub mode: Mode,
    pub edid: Option<EdidInfo>,
    pub connected: Option<bool>,
}

struct Player<'a> {
    control: &'a mut Control,
    kind: Ms9132Kind,
    context: RunContext<'a>,
    powered: bool,
}

impl Player<'_> {
    fn going(&self) -> Result<(), PanelError> {
        match self.context.stop.is_stopped() {
            true => Err(PanelError::Stopped),
            false => Ok(()),
        }
    }

    fn step(&mut self, report: &Report) -> Result<Data, PanelError> {
        self.going()?;
        self.powered |= report[..3] == [0xa6, 0x07, 0x01];
        let data = self.control.run(self.kind, report, self.context.clock)?;
        Ok(data)
    }

    /// Power up, registers and the 128 bytes of the EDID.
    fn power_up(&mut self) -> Result<Option<EdidInfo>, PanelError> {
        for report in tables::head(self.kind) {
            self.step(report)?;
        }
        let mut block = [0; BLOCK];
        let (quads, _) = block.as_chunks_mut::<4>();
        for (at, quad) in quads.iter_mut().enumerate() {
            // At most 124.
            let data = self.step(&edid_read((at * 4) as u8))?;
            quad.copy_from_slice(&data[..4]);
        }
        Ok(parse_edid(&block))
    }

    fn mode(&mut self, mode: Mode, pixels: Ms9132Pixels) -> Result<(), PanelError> {
        for report in tables::mode_block(mode, pixels) {
            self.step(&report)?;
        }
        Ok(())
    }

    fn ds339(&mut self, pixels: Ms9132Pixels) -> Result<Started, PanelError> {
        let edid = self.power_up()?;
        // A failure of this read is only a panel not reported.
        let connected = self.step(&tables::STATUS).ok().map(|data| data[0] == 1);
        let mode = choose_mode(self.kind, edid.as_ref().and_then(|edid| edid.size));
        self.step(&tables::STATUS)?;
        self.mode(mode, pixels)?;
        self.step(&tables::ACCEPT)?;
        self.context.clock.sleep(FIRST_PICTURE);
        Ok(Started {
            mode,
            edid,
            connected,
        })
    }

    fn vmax(&mut self, pixels: Ms9132Pixels) -> Result<Started, PanelError> {
        let edid = self.power_up()?;
        let mode = choose_mode(self.kind, None);
        self.mode(mode, pixels)?;
        for _ in 0..PULSES {
            self.going()?;
            self.control.exchange(&tables::PULSE, HID_TIMEOUT)?;
            self.context.clock.sleep(PULSE_WAIT);
        }
        for report in [tables::ACCEPT, tables::STATUS] {
            self.going()?;
            self.control.exchange(&report, HID_TIMEOUT)?;
            self.context.clock.sleep(STREAMING_WAIT);
        }
        Ok(Started {
            mode,
            edid,
            connected: None,
        })
    }

    /// The short sequence of the Linux port, for the DS339 alone.
    fn linux(&mut self, pixels: Ms9132Pixels) -> Result<Started, PanelError> {
        let mode = choose_mode(self.kind, None);
        for (report, wait) in tables::linux_startup(mode, pixels) {
            self.going()?;
            self.control.set(&report, HID_TIMEOUT)?;
            self.powered = true;
            self.context.clock.sleep(Duration::from_millis(wait));
        }
        Ok(Started {
            mode,
            edid: None,
            connected: None,
        })
    }

    /// Undoes the power on after a stop.
    fn power_off(&mut self) {
        // The stop is the answer whether or not this succeeds.
        let _ = self
            .control
            .run(self.kind, &tables::POWER_OFF, self.context.clock);
    }
}

/// Starts the panel of `kind` on an open HID interface.
pub(super) fn start<'a>(
    control: &'a mut Control,
    kind: Ms9132Kind,
    startup: Ms9132Startup,
    pixels: Ms9132Pixels,
    context: RunContext<'a>,
) -> Result<Started, PanelError> {
    let mut player = Player {
        control,
        kind,
        context,
        powered: false,
    };
    let started = match (startup, kind) {
        (Ms9132Startup::Linux, _) => player.linux(pixels),
        (Ms9132Startup::Windows, Ms9132Kind::Ds339) => player.ds339(pixels),
        (Ms9132Startup::Windows, Ms9132Kind::Vmax46) => player.vmax(pixels),
    };
    // The VMAX has no power off (`VD:397-416`).
    let stopped = matches!(started, Err(PanelError::Stopped));
    if stopped && player.powered && kind == Ms9132Kind::Ds339 {
        player.power_off();
    }
    started
}
