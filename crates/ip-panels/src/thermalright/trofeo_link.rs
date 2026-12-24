//! The opening of a Trofeo panel on HID: init and answer (`TDT:1613-1648`).

use std::time::Duration;

use ip_transport::{HidTransport, TransportError};

use super::channel::{Channel, HID_TIMEOUT, REPORT};
use super::chizhu_link::OPEN_TIMEOUT;
use super::opened::{Opened, Shape, pause, settle};
use super::trofeo::identify;
use super::upgrade::bulk_of;
use super::{Identity, ThermalrightConfig, ThermalrightLinks, ThermalrightModel, trofeo_init};
use crate::message::send_message;
use crate::{PanelError, RunContext};

const ATTEMPTS: u32 = 3;
const BETWEEN_ATTEMPTS: Duration = Duration::from_millis(500);
const BEFORE_INIT: Duration = Duration::from_millis(50);
const AFTER_INIT: Duration = Duration::from_millis(200);
const ANSWER: usize = 512;

/// Sends the init; false if it may be sent again, nothing of it having left.
fn init(hid: &mut dyn HidTransport, context: RunContext<'_>) -> Result<bool, PanelError> {
    let message = trofeo_init();
    let sent = send_message(&[&message], HID_TIMEOUT, context, |data, timeout| {
        hid.write_report(REPORT, data, timeout)
    });
    match sent {
        Ok(()) => Ok(true),
        Err(PanelError::Transport(
            TransportError::Timeout { transferred: 0 }
            | TransportError::ShortWrite { written: 0, .. },
        )) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Tries three times to have an answer to the init.
fn greet(
    hid: &mut dyn HidTransport,
    saved: &'static ThermalrightModel,
    context: RunContext<'_>,
) -> Result<Identity, PanelError> {
    for attempt in 0..ATTEMPTS {
        if attempt > 0 {
            pause(BETWEEN_ATTEMPTS, context)?;
        }
        pause(BEFORE_INIT, context)?;
        if !init(hid, context)? {
            continue;
        }
        pause(AFTER_INIT, context)?;
        let mut reply = [0; ANSWER];
        match hid.read_report(&mut reply, HID_TIMEOUT) {
            Ok(report) if report.len > 0 => return Ok(identify(&reply[..report.len], saved)),
            Err(TransportError::Disconnected) => {
                return Err(TransportError::Disconnected.into());
            }
            Ok(_) | Err(_) => {}
        }
    }
    Err(PanelError::Handshake("HID init failed after 3 attempts"))
}

/// `switches` to the bulk interface when the device has one.
pub(super) fn open(
    links: &mut ThermalrightLinks,
    config: &ThermalrightConfig,
    (saved, switches): (&'static ThermalrightModel, bool),
    reached: &mut bool,
    context: RunContext<'_>,
) -> Result<Opened, PanelError> {
    let (device, panels, claim) = links.trofeo(&config.location)?;
    let mut hid = links.opener.open_hid(&device, OPEN_TIMEOUT)?;
    *reached = true;
    let identity = greet(hid.as_mut(), saved, context)?;
    settle(context)?;
    let bulk = match switches {
        true => bulk_of(links, &device, panels),
        false => None,
    };
    let channel = match bulk {
        Some((bulk, out)) => Channel::Switched {
            bulk,
            out,
            _hid: hid,
        },
        None => Channel::Hid(hid),
    };
    Ok(Opened {
        shape: Shape::of(identity.model),
        channel,
        identity,
        claim,
    })
}
