//! What the opening of a panel of any protocol gives.

use std::time::Duration;

use super::channel::Channel;
use super::{Identity, MAX_JPEG_BYTES, ThermalrightModel};
use crate::claims::Claim;
use crate::{PanelError, RunContext};

/// Pause between the answer to the init and the first picture.
const SETTLE: Duration = Duration::from_millis(100);

/// What the answer says of the pictures to send, which is not always what the
/// model says.
#[derive(Debug, Clone, Copy)]
pub(super) struct Shape {
    pub width: u32,
    pub height: u32,
    /// Limit of the JPEG.
    pub limit: usize,
    /// Rows kept by the flicker fix, for the panels it is offered for.
    pub crop: Option<u32>,
}

impl Shape {
    /// The pictures of the model.
    pub fn of(model: &ThermalrightModel) -> Self {
        Self {
            width: model.width,
            height: model.height,
            limit: MAX_JPEG_BYTES,
            crop: None,
        }
    }
}

pub(super) struct Opened {
    pub channel: Channel,
    pub identity: Identity,
    pub shape: Shape,
    pub claim: Claim,
}

/// Waits `duration`; a stop ends the opening.
pub(super) fn pause(duration: Duration, context: RunContext<'_>) -> Result<(), PanelError> {
    let passed = context.wait(duration);
    passed.then_some(()).ok_or(PanelError::Stopped)
}

/// The wait before the first picture.
pub(super) fn settle(context: RunContext<'_>) -> Result<(), PanelError> {
    pause(SETTLE, context)
}
