//! A rectangle of revisions C and E: tiles of at most 80x80, each with its own
//! command and answer. The first one refused ends the rectangle.

use ip_frame::{Frame, PixelFormat, Rect};

use super::Revision;
use super::blocks::Blocks;
use super::rev_ce::BlockScreen;
use super::talk::Talk;
use crate::PanelError;

const TILE: u32 = 80;
const UPDATE: [u8; 5] = [0xcc, 0xef, 0x69, 0, 0];
const END: [u8; 2] = [0xef, 0x69];
/// Position and width before each row.
const ROW_HEADER: usize = 5;

impl BlockScreen {
    pub(super) fn tiles(
        &mut self,
        (x, y): (u32, u32),
        picture: &Frame,
        talk: &mut Talk<'_>,
    ) -> Result<bool, PanelError> {
        let format = match self.revision {
            Revision::C => PixelFormat::Bgr888,
            _ => PixelFormat::Bgra8888,
        };
        let whole = Rect::new(0, 0, picture.width(), picture.height());
        for tile in whole.tiles(TILE, TILE) {
            let pixels = picture.crop(tile)?.convert(format)?;
            let corner = (x + tile.x, y + tile.y);
            if !self.tile(corner, &pixels, talk)? {
                return Ok(false);
            }
            self.count = self.count.wrapping_add(1);
        }
        Ok(true)
    }

    fn tile(
        &mut self,
        corner: (u32, u32),
        pixels: &Frame,
        talk: &mut Talk<'_>,
    ) -> Result<bool, PanelError> {
        let rows = self.rows(corner, pixels);
        // At most (80 * 4 + 5) * 80 + 2 bytes, which fit in 16 bits.
        let length = (rows.len() as u16).to_be_bytes();
        let mut command = UPDATE.to_vec();
        command.extend_from_slice(&length);
        command.extend_from_slice(&[0; 3]);
        command.extend_from_slice(&self.count.to_be_bytes());
        let mut blocks = Blocks::one(&command);
        blocks.push(&rows, 0);
        self.send(&blocks, talk)?;
        let answer = self.status(talk)?;
        Ok(match self.revision {
            Revision::C => answer.starts_with(b"needReSend:0"),
            _ => !answer.starts_with(b"needReSend:1"),
        })
    }

    /// Each row with the place of its first pixel, then the end mark.
    fn rows(&self, (x, y): (u32, u32), pixels: &Frame) -> Vec<u8> {
        let stride = pixels.stride();
        let mut data =
            Vec::with_capacity(pixels.data().len() + pixels.height() as usize * ROW_HEADER);
        let [_, _, wide, narrow] = pixels.width().to_be_bytes();
        for (row, colors) in (y..).zip(pixels.data().chunks_exact(stride)) {
            let [_, high, middle, low] = (row * self.width + x).to_be_bytes();
            data.extend_from_slice(&[high, middle, low, wide, narrow]);
            data.extend_from_slice(colors);
        }
        data.extend_from_slice(&END);
        data
    }
}
