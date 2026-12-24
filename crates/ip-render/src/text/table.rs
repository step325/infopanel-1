//! `DrawTableSensorDisplay` of `PanelDraw`: the texts of a table, column by column.
//! Column widths are not scaled and the rotation of the item is ignored, as in the C#.

use ip_eval::{TableColumn, TableContent};
use ip_model::{ItemBase, TextStyle};

use super::TextRequest;
use super::draw::DrawString;
use super::item::{glow, request};
use crate::RenderError;
use crate::placement::position;
use crate::scene::Painter;

/// What is the same for every text of one table.
struct Lines<'a> {
    text: DrawString<'a>,
    /// Height of the letter `A`, which every line has.
    height: f32,
}

impl Painter<'_, '_> {
    /// Draws the cells of a table item.
    pub(crate) fn table(
        &mut self,
        base: &ItemBase,
        style: &TextStyle,
        table: &TableContent<'_>,
    ) -> Result<(), RenderError> {
        let scale = self.context.scale;
        let cell = TextRequest {
            width: 0,
            right_align: false,
            ..request(style, scale)
        };
        let letter = TextRequest {
            wrap: false,
            ellipsis: true,
            center_align: false,
            ..cell
        };
        let (_, height) = self.fonts.measure("A", &letter, self.font_scale)?;
        let text = DrawString {
            text: "",
            request: cell,
            color: &table.color,
            x: position(base.x, scale),
            y: position(base.y, scale),
            height: 0,
            rotation: 0,
            glow: glow(style),
        };
        let lines = Lines { text, height };
        for column in &table.columns {
            self.column(&lines, column, table.header)?;
        }
        Ok(())
    }

    fn column(
        &mut self,
        lines: &Lines<'_>,
        column: &TableColumn,
        header: bool,
    ) -> Result<(), RenderError> {
        let request = TextRequest {
            width: column.width,
            right_align: column.right_align,
            ..lines.text.request
        };
        let x = lines.text.x.saturating_add(column.x);
        let title = DrawString {
            text: &column.title,
            request,
            x,
            ..lines.text
        };
        if header {
            self.fonts.draw(self.canvas, &title, self.font_scale)?;
        }
        for (row, cell) in column.cells.iter().enumerate() {
            let Some(cell) = cell else {
                continue;
            };
            let line = row + usize::from(header);
            let y = (lines.text.y as f32 + lines.height * line as f32) as i32;
            let cell = DrawString {
                text: cell,
                y,
                ..title
            };
            self.fonts.draw(self.canvas, &cell, self.font_scale)?;
        }
        Ok(())
    }
}
