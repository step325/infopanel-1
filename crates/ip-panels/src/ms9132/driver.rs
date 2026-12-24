//! The driver of one saved MS9132 panel.

use ip_transport::{BulkTransport, DeviceInfo, Endpoint, OutEndpoint, TransportKind};

use super::choice::take;
use super::discovery::Ms9132Links;
use super::opening::{Taken, note_size};
use super::session::{Ms9132Session, describe};
use super::startup::{Started, start};
use super::video::Video;
use super::{
    MS9132_USB_ID, Ms9132Identity, Ms9132Kind, Ms9132Variant, ScreenSwitch, VIDEO_ENDPOINT,
};
use crate::claims::Claim;
use crate::{PanelDriver, PanelError, PanelSession, PanelSettings, RunContext, Slot};

/// What the settings file holds of one panel.
#[derive(Debug, Clone)]
pub struct Ms9132Config {
    /// Which of the two panels.
    pub kind: Ms9132Kind,
    /// `DeviceId`.
    pub device_id: String,
}

/// Drives one DS339 or VMAX 4.6".
pub struct Ms9132Driver {
    config: Ms9132Config,
    variant: Ms9132Variant,
    links: Ms9132Links,
    switch: ScreenSwitch,
    identity: Slot<Ms9132Identity>,
    /// Keeps the saved bridge from being taken by another driver.
    _saved: Claim,
}

/// The VMAX looks for its endpoint, `0x04` or else the last one that goes out
/// (`VD:164-192`); the DS339 uses `0x04`.
fn endpoint(kind: Ms9132Kind, bulk: &dyn BulkTransport) -> OutEndpoint {
    let fixed = OutEndpoint::new(VIDEO_ENDPOINT);
    if kind == Ms9132Kind::Ds339 {
        return fixed;
    }
    let outs = bulk.endpoints().into_iter();
    let outs: Vec<OutEndpoint> = outs
        .filter_map(|info| match info.endpoint {
            Endpoint::Out(out) => Some(out),
            Endpoint::In(_) => None,
        })
        .collect();
    match outs.contains(&fixed) {
        true => fixed,
        false => outs.last().copied().unwrap_or(fixed),
    }
}

impl Ms9132Driver {
    /// The driver of the panel saved in `config`, following Windows.
    #[must_use]
    pub fn new(config: Ms9132Config, links: Ms9132Links) -> Self {
        let mut saved = links.claims.reserve(&config.device_id);
        saved.note_kind(config.kind);
        Self {
            config,
            variant: Ms9132Variant::WINDOWS,
            links,
            switch: ScreenSwitch::default(),
            identity: Slot::default(),
            _saved: saved,
        }
    }

    /// The same driver following another variant.
    #[must_use]
    pub fn with_variant(mut self, variant: Ms9132Variant) -> Self {
        self.variant = variant;
        self
    }

    /// The screen switch, which only the VMAX has.
    #[must_use]
    pub fn screen_switch(&self) -> ScreenSwitch {
        self.switch.clone()
    }

    /// Where the panel tells who it is at every opening.
    #[must_use]
    pub fn identity(&self) -> Slot<Ms9132Identity> {
        self.identity.clone()
    }

    fn tell(&self, serial: Option<String>, started: &Started) {
        let name = started.edid.as_ref().and_then(|edid| edid.name.clone());
        self.identity.set(Ms9132Identity {
            serial,
            name,
            width: started.mode.width,
            height: started.mode.height,
            connected: started.connected,
        });
    }

    fn session(&self, taken: Taken, started: &Started, brightness: u8) -> Ms9132Session {
        let (kind, variant) = (self.config.kind, self.variant);
        let startup = variant.startup_of(kind);
        Ms9132Session {
            endpoint: endpoint(kind, taken.bulk.as_ref()),
            bulk: taken.bulk,
            control: taken.control,
            kind,
            variant,
            description: describe(kind, started.mode),
            brightness,
            video: Video::new(kind, startup, self.switch.clone()),
            broken: None,
            _claims: taken.claims,
        }
    }
}

impl PanelDriver for Ms9132Driver {
    fn recognizes(&self, info: &DeviceInfo) -> bool {
        let ours = matches!(info.kind, TransportKind::Bulk | TransportKind::Hid);
        ours && info.usb_id == Some(MS9132_USB_ID)
    }

    fn open(
        &mut self,
        settings: PanelSettings,
        context: RunContext<'_>,
    ) -> Result<Box<dyn PanelSession>, PanelError> {
        if context.stop.is_stopped() {
            return Err(PanelError::Stopped);
        }
        let kind = self.config.kind;
        let mut taken = take(&mut self.links, kind, &self.config.device_id, context)?;
        // From here the bridge is in use, not only being looked at.
        for claim in &mut taken.claims {
            claim.note_kind(kind);
        }
        let started = start(
            &mut taken.control,
            kind,
            self.variant.startup_of(kind),
            self.variant.pixels,
            context,
        )?;
        // What the startup read counts too, for a probe that got nothing.
        if let Some(size) = started.edid.as_ref().and_then(|edid| edid.size) {
            note_size(&taken.claims, size);
        }
        self.tell(taken.serial.clone(), &started);
        let brightness = settings.brightness.min(100);
        Ok(Box::new(self.session(taken, &started, brightness)))
    }
}
