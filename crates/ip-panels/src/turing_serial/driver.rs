//! The driver of one saved serial panel: port, settings and opening.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ip_frame::{AlphaType, PixelFormat};
use ip_transport::{DeviceInfo, SerialSettings, Timeout, TransportError};

use super::rev_a::RevisionA;
use super::rev_ce::BlockScreen;
use super::screen::Screen;
use super::session::SerialSession;
use super::talk::{Port, Talk};
use super::{Revision, SerialLinks, SerialVariant, TuringSerialModel};
use crate::{
    Cadence, LifecyclePolicy, PanelDescription, PanelDriver, PanelError, PanelSession,
    PanelSettings, RepeatPolicy, RunContext,
};

const BAUD_RATE: u32 = 115_200;
const OPEN_TIMEOUT: Timeout = Timeout::from_millis(2000);
const IO_TIMEOUT: Timeout = Timeout::from_millis(1000);
const SLOW_TIMEOUT: Timeout = Timeout::from_millis(5000);

/// Drives the panel saved with one model, device identifier and port.
pub struct TuringSerialDriver {
    model: TuringSerialModel,
    saved_id: String,
    saved_port: String,
    links: SerialLinks,
    variant: SerialVariant,
    /// Left by a session cut in the middle of a message; that of the links.
    owed: Arc<AtomicUsize>,
}

impl TuringSerialDriver {
    /// `saved_id` and `saved_port` are the `DeviceId` and `DeviceLocation` of
    /// the settings. The Windows behaviour is followed. What the panel is owed
    /// of a message cut short is in `links.debts`, so that a driver made after
    /// a stop still makes it up.
    #[must_use]
    pub fn new(
        model: TuringSerialModel,
        saved_id: &str,
        saved_port: &str,
        links: SerialLinks,
    ) -> Self {
        let owed = links.debts.of(model, saved_id, saved_port);
        Self {
            model,
            saved_id: saved_id.to_owned(),
            saved_port: saved_port.to_owned(),
            links,
            variant: SerialVariant::WINDOWS,
            owed,
        }
    }

    /// The same driver following another variant.
    #[must_use]
    pub fn with_variant(mut self, variant: SerialVariant) -> Self {
        self.variant = variant;
        self
    }

    fn settings(&self) -> SerialSettings {
        let settings = SerialSettings::new(BAUD_RATE);
        match self.model.revision() {
            Revision::A if !self.variant.rev_a_control_lines => settings,
            _ => settings.with_dtr_rts(),
        }
    }

    fn screen(&self) -> Box<dyn Screen> {
        let revision = self.model.revision();
        if revision == Revision::A {
            return Box::new(RevisionA);
        }
        // Without the true size the library keeps that of the 8.8" for any E.
        let (width, height) = match self.model {
            TuringSerialModel::Rev2Inch if !self.variant.true_round_size => (480, 1920),
            model => model.size(),
        };
        Box::new(BlockScreen {
            revision,
            variant: self.variant,
            width,
            height,
            count: 0,
        })
    }

    /// The port of the saved panel, ready. A panel that is not there has been
    /// unplugged or switched off: it starts over and is owed nothing. One plugged
    /// in again between two openings cannot be told apart.
    fn port(&mut self, context: RunContext<'_>) -> Result<Port, PanelError> {
        let port = self.open_port(context);
        let gone = PanelError::Transport(TransportError::Disconnected);
        if let Err(error) = &port
            && (*error == PanelError::NotFound || *error == gone)
        {
            self.owed.store(0, Ordering::Relaxed);
        }
        port
    }

    fn open_port(&mut self, context: RunContext<'_>) -> Result<Port, PanelError> {
        let settings = self.settings();
        let (saved_id, saved_port) = (&self.saved_id, &self.saved_port);
        let device = self
            .links
            .resolve(self.model, saved_id, saved_port, context)?;
        let mut transport = self
            .links
            .opener
            .open_serial(&device, &settings, OPEN_TIMEOUT)?;
        transport.discard_input(IO_TIMEOUT)?;
        transport.discard_output(IO_TIMEOUT)?;
        let slow = self.model.revision() == Revision::E && self.variant.rev_e_five_seconds;
        let timeout = if slow { SLOW_TIMEOUT } else { IO_TIMEOUT };
        let owed = self.owed.clone();
        Ok(Port {
            transport,
            timeout,
            owed,
        })
    }

    fn description(&self) -> PanelDescription {
        let (width, height) = self.model.size();
        PanelDescription {
            model: self.model.name(),
            width,
            height,
            format: PixelFormat::Bgra8888,
            alpha: AlphaType::Premultiplied,
            // The C# writes nothing when nothing changed.
            repeat: RepeatPolicy::Skip,
            // Only the target rate paces the loop.
            cadence: Cadence {
                send_time_percent: 0,
            },
            max_frame_bytes: None,
            max_fps: 60,
        }
    }
}

fn going(context: RunContext<'_>) -> Result<(), PanelError> {
    match context.stop.is_stopped() {
        true => Err(PanelError::Stopped),
        false => Ok(()),
    }
}

impl PanelDriver for TuringSerialDriver {
    fn recognizes(&self, info: &DeviceInfo) -> bool {
        super::discovery::is_port_of(info, self.model)
    }

    fn lifecycle_policy(&self) -> LifecyclePolicy {
        LifecyclePolicy::supervised()
    }

    fn open(
        &mut self,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        going(context)?;
        let mut port = self.port(context)?;
        let mut screen = self.screen();
        let mut talk = Talk::running(&mut port, context);
        talk.realign()?;
        screen.greet(&mut talk)?;
        going(context)?;
        screen.on(&mut talk)?;
        screen.light(settings.brightness.min(100), &mut talk)?;
        let discards = self.model.revision() == Revision::E && self.variant.rev_e_discards_on_close;
        Ok(Box::new(SerialSession {
            port,
            screen,
            description: self.description(),
            partials: self.model.partials(),
            discards,
            shown: None,
            settled: false,
        }))
    }
}
