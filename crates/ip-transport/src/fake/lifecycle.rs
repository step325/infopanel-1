//! What unplugging and closing do to a fake device.

use super::state::State;
use crate::TransportKind;

impl State {
    /// Unplugs the device: the channels open now stay dead.
    pub fn unplug(&mut self) {
        self.gone = true;
        self.generation += 1;
    }

    /// Plugs the device back in, with nothing halted or buffered.
    pub fn replug(&mut self) {
        self.gone = false;
        self.halted.clear();
        self.bulk_rest.clear();
        self.drop_arrived();
    }

    /// Loses what the system holds for a channel being closed.
    pub fn forget_input(&mut self, kind: TransportKind) {
        match kind {
            TransportKind::Bulk => self.bulk_rest.clear(),
            TransportKind::Serial => self.drop_arrived(),
            TransportKind::Hid | TransportKind::Scsi => {}
        }
    }

    /// Throws away the end of a serial arrival read only in part.
    pub fn drop_arrived(&mut self) {
        if matches!(self.replies.front(), Some(Ok(reply)) if reply.arrived) {
            self.replies.pop_front();
        }
    }
}
