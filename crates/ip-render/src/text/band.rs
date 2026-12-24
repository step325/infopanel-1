//! The band across the top of a window that tells its frame rate (`PanelDraw.Run`, when
//! the profile has `ShowFps`).

use ip_model::Profile;
use skia_safe::{Color, Rect};

use super::draw::DrawString;
use super::{FontChoice, TextRequest};
use crate::RenderError;
use crate::decorate::FpsReading;
use crate::paint::fill;
use crate::scene::Painter;

const HEIGHT: i32 = 15;
/// Before the name, and after the figures.
const MARGIN: i32 = 5;
const BACKGROUND: u32 = 0x8400_0000;
const COLOR: &str = "#FF00FF00";
/// The C# says `OpenGL` for a window drawn by the graphics card; here there is none.
const ENGINE: &str = "CPU";

/// Consolas 10, on as many lines as the width makes it, with an ellipsis.
fn request(width: i32, right_align: bool) -> TextRequest<'static> {
    TextRequest {
        font: FontChoice {
            family: "Consolas",
            style: "Regular",
            bold: false,
            italic: false,
        },
        size: 10,
        underline: false,
        strikeout: false,
        wrap: false,
        ellipsis: true,
        width: width.max(0),
        right_align,
        center_align: false,
    }
}

impl Painter<'_, '_> {
    /// The name of the profile at the left and the figures at the right. It is as wide as
    /// the profile and is not scaled with the frame.
    pub(crate) fn fps_band(
        &mut self,
        profile: &Profile,
        fps: FpsReading,
    ) -> Result<(), RenderError> {
        let width = profile.width;
        let band = Rect::new(0.0, 0.0, width as f32, HEIGHT as f32);
        self.canvas.draw_rect(band, &fill(Color::new(BACKGROUND)));
        let FpsReading {
            frames_per_second,
            frame_time_ms,
        } = fps;
        let figures = format!("{ENGINE} | FPS {frames_per_second} | {frame_time_ms}ms");
        let name = DrawString {
            text: &profile.name,
            request: request(width, false),
            color: COLOR,
            x: MARGIN,
            y: 0,
            height: HEIGHT,
            rotation: 0,
            glow: None,
        };
        let figures = DrawString {
            text: &figures,
            request: request(width.saturating_sub(MARGIN), true),
            x: 0,
            ..name
        };
        self.fonts.draw(self.canvas, &name, self.font_scale)?;
        self.fonts.draw(self.canvas, &figures, self.font_scale)
    }
}
