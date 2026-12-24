//! What the two protocols offer to the session.

use ip_frame::Frame;

use super::talk::Talk;
use crate::PanelError;

/// The commands of one revision.
pub(super) trait Screen: Send {
    /// Makes itself known and checks who answers.
    fn greet(&mut self, talk: &mut Talk<'_>) -> Result<(), PanelError>;

    /// Turns the screen on.
    fn on(&mut self, talk: &mut Talk<'_>) -> Result<(), PanelError>;

    /// Turns the screen off: the whole exit sequence.
    fn off(&mut self, talk: &mut Talk<'_>) -> Result<(), PanelError>;

    /// Sets the brightness, in percent up to 100.
    fn light(&mut self, percent: u8, talk: &mut Talk<'_>) -> Result<(), PanelError>;

    /// Shows a premultiplied BGRA picture with its corner at `at`. False if the
    /// panel wants the whole picture again.
    fn draw(
        &mut self,
        at: (u32, u32),
        picture: &Frame,
        talk: &mut Talk<'_>,
    ) -> Result<bool, PanelError>;
}
