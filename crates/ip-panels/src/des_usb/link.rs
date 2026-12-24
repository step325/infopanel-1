//! One exchange with an open screen: flush, command, picture, answer.

use std::time::Duration;

use ip_transport::{BulkTransport, Clock, InEndpoint, OutEndpoint, Timeout, TransportError};

use super::stamp::TimeBase;
use super::{Family, command_packet};
use crate::{ExitBudget, PanelError, RunContext};

const OUT: OutEndpoint = OutEndpoint::new(0x01);
const IN: InEndpoint = InEndpoint::new(0x81);
const REPLY: usize = 512;

const PICTURE_LEVEL: u8 = 122;
/// Buffer level above which the Lian Li is waited for, and the level waited.
const FULL: u8 = 3;
const DRAINED: u8 = 2;
const QUESTIONS: usize = 1000;
const BETWEEN_QUESTIONS: Duration = Duration::from_millis(2);

pub(super) struct Link {
    pub bulk: Box<dyn BulkTransport>,
    pub family: Family,
    pub base: TimeBase,
}

impl Link {
    /// Sends one command, with its picture if it has one, and returns the
    /// answer; none when a Lian Li takes a picture without a word. With a
    /// `budget` no transfer goes past it.
    pub(super) fn exchange(
        &mut self,
        (command, args): (u8, &[u8]),
        picture: Option<&[u8]>,
        clock: &dyn Clock,
        budget: Option<&ExitBudget<'_>>,
    ) -> Result<Option<[u8; REPLY]>, PanelError> {
        let time = self.base.millis(clock.wall_time());
        let packet = command_packet(self.family, command, time, args)?;
        self.bulk.drain(IN)?;
        match picture {
            // The Lian Li stops answering if the two travel apart.
            Some(data) if self.family == Family::LianLi => {
                self.write(&[&packet[..], data].concat(), budget)?;
            }
            Some(data) => {
                self.write(&packet, budget)?;
                self.write(data, budget)?;
            }
            None => self.write(&packet, budget)?,
        }
        self.answer(picture.is_some(), budget)
    }

    /// Sends a command whose outcome the C# does not look at.
    pub(super) fn attempt(&mut self, command: (u8, &[u8]), clock: &dyn Clock) {
        let _ = self.exchange(command, None, clock, None);
    }

    /// Sends a picture and, if the buffer of a Lian Li is full, waits for room.
    pub(super) fn push(
        &mut self,
        command: u8,
        picture: &[u8],
        context: RunContext<'_>,
    ) -> Result<(), PanelError> {
        let length = u32::try_from(picture.len())
            .map_err(|_| PanelError::Message("picture too long"))?
            .to_be_bytes();
        let reply = self.exchange((command, &length), Some(picture), context.clock, None)?;
        let full = reply.is_some_and(|reply| reply[8] > FULL);
        if full && self.family == Family::LianLi {
            self.wait_for_room(context);
        }
        Ok(())
    }

    /// `WaitForBufferDrain`: asks the level until it is low or unknown.
    fn wait_for_room(&mut self, context: RunContext<'_>) {
        for _ in 0..QUESTIONS {
            if context.stop.is_stopped() {
                break;
            }
            match self.exchange((PICTURE_LEVEL, &[]), None, context.clock, None) {
                Ok(Some(reply)) if reply[8] > DRAINED => context.clock.sleep(BETWEEN_QUESTIONS),
                _ => break,
            }
        }
    }

    fn write(&mut self, data: &[u8], budget: Option<&ExitBudget<'_>>) -> Result<(), PanelError> {
        let timeout = within(self.family.write_timeout(), budget)?;
        Ok(self.bulk.write(OUT, data, timeout)?)
    }

    fn answer(
        &mut self,
        picture: bool,
        budget: Option<&ExitBudget<'_>>,
    ) -> Result<Option<[u8; REPLY]>, PanelError> {
        let timeout = within(self.family.reply_timeout(picture), budget)?;
        let mut reply = [0; REPLY];
        match self.bulk.read(IN, &mut reply, timeout) {
            Ok(REPLY) => Ok(Some(reply)),
            Ok(length) => Err(PanelError::Response(length)),
            Err(TransportError::Timeout { .. }) if picture && self.family.silent_pictures() => {
                Ok(None)
            }
            Err(error) => Err(error.into()),
        }
    }
}

/// The deadline of a transfer, or a timeout once the budget is spent.
fn within(longest: Timeout, budget: Option<&ExitBudget<'_>>) -> Result<Timeout, PanelError> {
    let Some(budget) = budget else {
        return Ok(longest);
    };
    let left = budget.timeout(longest);
    Ok(left.ok_or(TransportError::Timeout { transferred: 0 })?)
}
