//! The columns and cells of a table item (`PanelDraw.DrawTableSensorDisplay`).

use std::borrow::Cow;

use ip_dotnet::xml::parse_i32;
use ip_model::TableSensorItem;
use ip_sensors::{Cell, SensorId, Snapshot, Table, Value};

use crate::Locale;
use crate::color::hashed;
use crate::reading::plugin_number;

/// Pixels between two columns.
const GAP: i32 = 10;

/// What a table item draws. Every line, header included, is as high as the letter `A`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableContent<'a> {
    /// The first line holds the titles.
    pub header: bool,
    /// Color of every text.
    pub color: Cow<'a, str>,
    /// The columns the format of the item asks for, from the left.
    pub columns: Vec<TableColumn>,
}

/// One drawn column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumn {
    /// Left edge, in pixels of the profile from that of the item.
    pub x: i32,
    /// Width of the box of each text.
    pub width: i32,
    /// Aligned to the right of the box; never the first entry of the format.
    pub right_align: bool,
    /// Name of the column.
    pub title: String,
    /// One per row; `None` where the row has no such cell.
    pub cells: Vec<Option<String>>,
}

/// The `column:width` of one entry of the format, for a column the table has.
fn entry(part: &str, table: &Table) -> Option<(usize, i32)> {
    let (column, width) = part.split_once(':')?;
    // A negative column makes the C# throw and lose the frame: it is skipped.
    let column = usize::try_from(parse_i32(column).ok()?).ok()?;
    let width = parse_i32(width).ok()?;
    (column < table.columns.len()).then_some((column, width))
}

fn cell_text(cell: &Cell, locale: &Locale) -> String {
    match cell {
        Cell::Text(text) => text.to_string(),
        Cell::Number { numbers, unit } => plugin_number(numbers.now, unit, locale),
    }
}

/// The content of the item, or `None` when its plugin sensor is not a table; the item
/// then writes `Invalid sensor`.
pub fn table_content<'a>(
    item: &'a TableSensorItem,
    snapshot: &Snapshot,
    locale: &Locale,
) -> Option<TableContent<'a>> {
    // The table always comes from a plugin, whatever `SensorType` says.
    let id = SensorId::Plugin(item.plugin_sensor_id.as_str().into());
    let Value::Table(table) = &snapshot.get(&id)?.value else {
        return None;
    };
    let rows = usize::try_from(item.max_rows).unwrap_or(0);
    let mut x = 0_i32;
    let mut columns = Vec::new();
    for (position, part) in item.table_format.split('|').enumerate() {
        let Some((column, width)) = entry(part, table) else {
            continue;
        };
        let cell = |row: &Vec<Cell>| row.get(column).map(|cell| cell_text(cell, locale));
        columns.push(TableColumn {
            x,
            width,
            right_align: position != 0 && item.style.right_align,
            title: table.columns[column].to_string(),
            cells: table.rows.iter().take(rows).map(cell).collect(),
        });
        x = x.saturating_add(width).saturating_add(GAP);
    }
    Some(TableContent {
        header: item.show_header,
        color: hashed(&item.style.color),
        columns,
    })
}
