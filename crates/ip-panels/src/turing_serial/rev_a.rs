//! Revision A: six byte commands with the number last, and pictures as RGB565
//! rectangles, low byte first. The panel never answers.

use std::iter::once;

use ip_frame::{Frame, PixelFormat};

use super::screen::Screen;
use super::talk::Talk;
use crate::PanelError;

const SCREEN_OFF: u8 = 108;
const SCREEN_ON: u8 = 109;
const SET_BRIGHTNESS: u8 = 110;
const DISPLAY_BITMAP: u8 = 197;
/// The C# writes a picture in one go without a deadline. In pieces each has one
/// and a stop is seen between them: at 115200 baud a piece takes 0.36 s.
const PIECE: usize = 4096;

pub(super) struct RevisionA;

fn command(id: u8, data: [u8; 5]) -> [u8; 6] {
    let [a, b, c, d, e] = data;
    [a, b, c, d, e, id]
}

/// The level is inverted: 0 is full light.
fn brightness(percent: u8) -> [u8; 6] {
    let level = 255 - (f32::from(percent) / 100.0 * 255.0) as u8;
    command(SET_BRIGHTNESS, [level >> 2, (level & 3) << 6, 0, 0, 0])
}

/// The corners, ten bits each; the panel is smaller than 1024 pixels.
fn rectangle(x: u32, y: u32, width: u32, height: u32) -> [u8; 6] {
    let (right, bottom) = (x + width - 1, y + height - 1);
    let data = [
        x >> 2,
        ((x & 3) << 6) + (y >> 4),
        ((y & 15) << 4) + (right >> 6),
        ((right & 63) << 2) + (bottom >> 8),
        bottom & 255,
    ];
    command(DISPLAY_BITMAP, data.map(|value| value as u8))
}

impl Screen for RevisionA {
    fn greet(&mut self, _talk: &mut Talk<'_>) -> Result<(), PanelError> {
        Ok(())
    }

    fn on(&mut self, talk: &mut Talk<'_>) -> Result<(), PanelError> {
        talk.send(&command(SCREEN_ON, [0; 5]))
    }

    fn off(&mut self, talk: &mut Talk<'_>) -> Result<(), PanelError> {
        talk.send(&command(SCREEN_OFF, [0; 5]))
    }

    fn light(&mut self, percent: u8, talk: &mut Talk<'_>) -> Result<(), PanelError> {
        talk.send(&brightness(percent))
    }

    fn draw(
        &mut self,
        (x, y): (u32, u32),
        picture: &Frame,
        talk: &mut Talk<'_>,
    ) -> Result<bool, PanelError> {
        let pixels = picture.convert(PixelFormat::Rgb565Le)?;
        let header = rectangle(x, y, picture.width(), picture.height());
        let pieces = pixels.data().chunks(PIECE);
        let writes: Vec<&[u8]> = once(&header[..]).chain(pieces).collect();
        talk.message(&writes)?;
        Ok(true)
    }
}
