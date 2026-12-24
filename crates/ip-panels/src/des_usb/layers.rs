//! What a Lian Li is told before its first frame
//! (`LianLiPanelDeviceTask.PrepareImageLayers`): the clock, a transparent
//! picture over a black one and the frame rate.

use std::time::Duration;

use ip_frame::{Frame, PixelFormat};

use super::DesUsbModel;
use super::link::Link;
use super::pictures::Pictures;
use super::stamp::clock_args;
use crate::{PanelError, RunContext};

const SET_FRAME_RATE: u8 = 15;
const SYNC_CLOCK: u8 = 51;
const STOP_CLOCK: u8 = 52;
const PUSH_JPEG: u8 = 101;
const PUSH_PNG: u8 = 102;
const BLACK_QUALITY: u8 = 95;
const PAUSE: Duration = Duration::from_millis(50);

fn pause(context: RunContext<'_>) -> Result<(), PanelError> {
    let passed = context.wait(PAUSE);
    passed.then_some(()).ok_or(PanelError::Stopped)
}

/// Sends the five preparations. As in the C#, their outcome is not checked: the
/// sync that follows tells if the screen is still there.
pub(super) fn prepare(
    link: &mut Link,
    pictures: &Pictures,
    model: &DesUsbModel,
    frame_rate: u8,
    context: RunContext<'_>,
) -> Result<(), PanelError> {
    let date = clock_args(context.clock.wall_time());
    link.attempt((SYNC_CLOCK, &date), context.clock);
    pause(context)?;
    link.attempt((STOP_CLOCK, &[0]), context.clock);
    pause(context)?;
    if let Some(clear) = model.clear_layer {
        let _ = link.push(PUSH_PNG, clear, context);
    }
    pause(context)?;
    let black = Frame::black(model.width, model.height, PixelFormat::Bgra8888)?;
    if let Ok(picture) = pictures.encode(&black, BLACK_QUALITY) {
        let _ = link.push(PUSH_JPEG, &picture, context);
    }
    pause(context)?;
    link.attempt((SET_FRAME_RATE, &[frame_rate]), context.clock);
    Ok(())
}
