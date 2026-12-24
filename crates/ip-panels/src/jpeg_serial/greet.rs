//! The presentation of each protocol at the opening.

use std::time::Duration;

use super::command::{DEVICE_INFO, LIGHT, PIPELINE_RESET, jl_command};
use super::identity::{Ds916Identity, parse_ds916_identity};
use super::info::{JlInfo, parse_jl_info};
use super::port::{IO, Port};
use super::reply::{self, Reader};
use crate::{PanelError, RunContext};

/// Asks a DS916 who it is.
const HELLO: [u8; 4] = [0xf0, 0xa5, 0x5a, 0x0f];
/// The reply comes in one burst; the C# listens this long all the same.
const BURST: Duration = Duration::from_millis(300);
const LONGEST_IDENTITY: usize = 64;
const BEFORE_RETRY: Duration = Duration::from_millis(1000);
/// Around the reset of the pipe of a JL.
const SETTLE: Duration = Duration::from_millis(200);

fn wait(context: RunContext<'_>, time: Duration) -> Result<(), PanelError> {
    match context.wait(time) {
        true => Ok(()),
        false => Err(PanelError::Stopped),
    }
}

/// One question and what comes back.
fn ask_identity(
    port: &mut Port,
    context: RunContext<'_>,
) -> Result<Option<Ds916Identity>, PanelError> {
    port.transport.discard_input(IO)?;
    port.send(&[&HELLO], context)?;
    let mut heard = [0; LONGEST_IDENTITY];
    let mut filled = Reader::new(port, context, IO.as_duration()).some(&mut heard)?;
    if filled == 0 {
        return Ok(None);
    }
    let mut burst = Reader::new(port, context, BURST);
    while filled < LONGEST_IDENTITY {
        match burst.some(&mut heard[filled..])? {
            0 => break,
            read => filled += read,
        }
    }
    Ok(parse_ds916_identity(&heard[..filled]))
}

/// Asks twice, a second apart (`JonsboPanelDeviceTask.cs:66-82`).
pub(super) fn ds916(port: &mut Port, context: RunContext<'_>) -> Result<Ds916Identity, PanelError> {
    port.transport.discard_input(IO)?;
    if let Some(identity) = ask_identity(port, context)? {
        return Ok(identity);
    }
    wait(context, BEFORE_RETRY)?;
    let identity = ask_identity(port, context)?;
    identity.ok_or(PanelError::Handshake("no identity reply"))
}

/// What a single byte of reply means (`JL-PROTOCOL.md:50-61`).
fn error_byte(code: u8) -> &'static str {
    match code {
        1 => "getDeviceInfo: the operation failed",
        2 => "getDeviceInfo: the panel is out of memory",
        3 => "getDeviceInfo: the storage of the panel is full",
        4 => "getDeviceInfo: the SD card of the panel is full",
        5 => "getDeviceInfo: file not found",
        6 => "getDeviceInfo: file open failed",
        7 => "getDeviceInfo: file write failed",
        _ => "getDeviceInfo failed",
    }
}

fn device_info(port: &mut Port, context: RunContext<'_>) -> Result<JlInfo, PanelError> {
    port.send(&[&jl_command(DEVICE_INFO, &[])], context)?;
    let payload = reply::frame(port, context)?.unwrap_or_default();
    if let [code] = payload[..] {
        return Err(PanelError::Handshake(error_byte(code)));
    }
    let info = parse_jl_info(&payload);
    let info = info.ok_or(PanelError::Handshake("getDeviceInfo failed"))?;
    match info.status {
        200 => Ok(info),
        _ => Err(PanelError::Handshake("getDeviceInfo refused")),
    }
}

/// Resets the pipe, asks who is there and sets the backlight. A handshake that
/// fails or is stopped is followed by the close command, as the C# sends it on
/// disposing.
pub(super) fn jl(
    port: &mut Port,
    brightness: u8,
    context: RunContext<'_>,
) -> Result<JlInfo, PanelError> {
    wait(context, SETTLE)?;
    port.send(&[&PIPELINE_RESET], context)?;
    wait(context, SETTLE)?;
    port.transport.discard_input(IO)?;
    let mut answer = device_info(port, context);
    if context.stop.is_stopped() {
        answer = Err(PanelError::Stopped);
    }
    match answer {
        Ok(info) => {
            port.send(&[&jl_command(LIGHT, &[brightness])], context)?;
            Ok(info)
        }
        Err(error) => {
            // The cause counts, whatever becomes of the goodbye.
            let _ = port.goodbye(&context.farewell());
            Err(error)
        }
    }
}
