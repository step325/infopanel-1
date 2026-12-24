//! What goes on the HID interface after each picture: the status read, and the
//! turning on of the output once pictures are on the way.

use std::time::Duration;

use ip_transport::{Clock, TransportError};

use super::control::{Control, HID_TIMEOUT};
use super::tables::{self, ENABLE_VIDEO, screen_switch};
use super::{Ms9132Kind, Ms9132Startup, ScreenSwitch};

/// Pictures of the DS339 before its output is turned on. Turned on earlier, the
/// chip stops draining the endpoint (`MSD:28-34`).
const PICTURES_BEFORE_VIDEO: u32 = 2;
const STATUS_PERIOD: Duration = Duration::from_millis(500);

pub(super) struct Video {
    kind: Ms9132Kind,
    startup: Ms9132Startup,
    switch: ScreenSwitch,
    /// Pictures sent, as far as it matters.
    pictures: u32,
    /// The screen switch the VMAX was last told.
    told: Option<bool>,
    polled: Option<Duration>,
}

impl Video {
    pub fn new(kind: Ms9132Kind, startup: Ms9132Startup, switch: ScreenSwitch) -> Self {
        Self {
            kind,
            startup,
            switch,
            pictures: 0,
            told: None,
            polled: None,
        }
    }

    /// Fails only if the output of the DS339 cannot be turned on.
    pub fn after_picture(
        &mut self,
        control: &mut Control,
        clock: &dyn Clock,
    ) -> Result<(), TransportError> {
        match (self.startup, self.kind) {
            (Ms9132Startup::Linux, _) => Ok(()),
            (_, Ms9132Kind::Ds339) => self.ds339(control, clock),
            (_, Ms9132Kind::Vmax46) => {
                self.vmax(control, clock);
                Ok(())
            }
        }
    }

    fn ds339(&mut self, control: &mut Control, clock: &dyn Clock) -> Result<(), TransportError> {
        // Read once a picture, as the original application does; its 108 ms
        // are part of the pace. A failure is nothing.
        let _ = control.run(self.kind, &tables::STATUS, clock);
        self.pictures = self.pictures.saturating_add(1);
        if self.pictures == PICTURES_BEFORE_VIDEO {
            for report in ENABLE_VIDEO {
                control.run(self.kind, &report, clock)?;
            }
        }
        Ok(())
    }

    fn vmax(&mut self, control: &mut Control, clock: &dyn Clock) {
        let now = clock.now();
        let due = self
            .polled
            .is_none_or(|last| now.saturating_sub(last) >= STATUS_PERIOD);
        if due {
            self.polled = Some(now);
            let _ = control.exchange(&tables::STATUS, HID_TIMEOUT);
        }
        let on = self.switch.is_on();
        if self.told == Some(on) {
            return;
        }
        // A failure leaves it untold: tried again after the next picture.
        let told = screen_switch(on)
            .iter()
            .try_for_each(|report| control.run(self.kind, report, clock).map(drop));
        if told.is_ok() {
            self.told = Some(on);
        }
    }
}
