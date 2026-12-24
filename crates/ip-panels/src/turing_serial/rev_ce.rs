//! Revisions C and E, one driver with a few differences: the greeting, the
//! bytes per pixel of a tile and what counts as a failed tile.

use ip_frame::{Frame, PixelFormat};

use super::blocks::Blocks;
use super::screen::Screen;
use super::talk::Talk;
use super::{Revision, SerialVariant};
use crate::PanelError;

const HELLO: [u8; 12] = [0x01, 0xef, 0x69, 0, 0, 0, 0x01, 0, 0, 0, 0xc5, 0xd3];
const SET_BRIGHTNESS: [u8; 10] = [0x7b, 0xef, 0x69, 0, 0, 0, 0x01, 0, 0, 0];
const START: u8 = 0x2c;
const PRE_UPDATE: [u8; 7] = [0x86, 0xef, 0x69, 0, 0, 0, 0x01];
const QUERY_STATUS: [u8; 7] = [0xcf, 0xef, 0x69, 0, 0, 0, 0x01];
/// Bytes of an answer, and of the buffer of the greeting.
const ANSWER: usize = 1024;

pub(super) struct BlockScreen {
    pub revision: Revision,
    pub variant: SerialVariant,
    /// The size the panel is taken to have.
    pub width: u32,
    pub height: u32,
    /// Tiles accepted since the last whole picture.
    pub count: u32,
}

impl BlockScreen {
    pub fn send(&self, blocks: &Blocks, talk: &mut Talk<'_>) -> Result<(), PanelError> {
        blocks.send(self.variant.grouped_blocks, talk)
    }

    /// The DLL waits for 1024 bytes or a silence, and for no longer than this.
    pub fn answer(&self, talk: &mut Talk<'_>) -> Result<Vec<u8>, PanelError> {
        let within = talk.read_time() * 2;
        talk.hear(ANSWER, false, within)
    }

    pub fn status(&self, talk: &mut Talk<'_>) -> Result<Vec<u8>, PanelError> {
        self.send(&Blocks::one(&QUERY_STATUS), talk)?;
        self.answer(talk)
    }

    /// Whether the greeting read is that of this revision.
    fn known(&self, greeting: &[u8]) -> bool {
        match (self.revision, self.variant.exact_greeting) {
            (Revision::C, false) => greeting.starts_with(b"chs_5inch"),
            (Revision::C, true) => greeting.len() == 23 && greeting.starts_with(b"chs_5inch"),
            (_, false) => greeting.starts_with(b"chs_"),
            (_, true) => {
                let wide =
                    greeting.starts_with(b"chs_88inch") || greeting.starts_with(b"chs_113inch");
                greeting.len() == 24 && wide
            }
        }
    }

    /// Start, announce, every pixel as `B G R FF`, then two questions whose
    /// answers the DLL ignores.
    fn whole(&mut self, picture: &Frame, talk: &mut Talk<'_>) -> Result<bool, PanelError> {
        let [_, high, middle, low] = (self.width * self.height * 4).to_be_bytes();
        let mut blocks = Blocks::default();
        blocks.push(&[START], START);
        blocks.push(&[0xc8, 0xef, 0x69, 0, high, middle, low], 0);
        blocks.push(picture.convert(PixelFormat::Bgra8888)?.data(), 0);
        blocks.push(&PRE_UPDATE, 0);
        self.send(&blocks, talk)?;
        self.answer(talk)?;
        self.status(talk)?;
        self.count = 0;
        Ok(true)
    }
}

impl Screen for BlockScreen {
    fn greet(&mut self, talk: &mut Talk<'_>) -> Result<(), PanelError> {
        self.send(&Blocks::one(&HELLO), talk)?;
        let within = talk.read_time() * 3;
        let greeting = match (self.variant.exact_greeting, self.revision) {
            (false, _) => talk.hear(ANSWER, true, within)?,
            (true, Revision::C) => talk.hear(23, false, within)?,
            (true, _) => talk.hear(24, false, within)?,
        };
        match self.known(&greeting) {
            true => Ok(()),
            false => Err(PanelError::Handshake("unknown greeting")),
        }
    }

    fn on(&mut self, talk: &mut Talk<'_>) -> Result<(), PanelError> {
        self.light(100, talk)
    }

    fn off(&mut self, talk: &mut Talk<'_>) -> Result<(), PanelError> {
        self.light(0, talk)
    }

    fn light(&mut self, percent: u8, talk: &mut Talk<'_>) -> Result<(), PanelError> {
        let mut message = SET_BRIGHTNESS.to_vec();
        message.push(percent);
        self.send(&Blocks::one(&message), talk)
    }

    fn draw(
        &mut self,
        at: (u32, u32),
        picture: &Frame,
        talk: &mut Talk<'_>,
    ) -> Result<bool, PanelError> {
        let size = (picture.width(), picture.height());
        match at == (0, 0) && size == (self.width, self.height) {
            true => self.whole(picture, talk),
            false => self.tiles(at, picture, talk),
        }
    }
}
