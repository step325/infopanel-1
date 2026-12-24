//! What every item of the text family shows.

use std::borrow::Cow;

use ip_dotnet::{DateTimeValue, format_date_time, to_upper};
use ip_model::{CalendarItem, ClockItem, DisplayItem, TextStyle};
use ip_sensors::Snapshot;

use crate::Locale;
use crate::color::{hashed, sensor_color};
use crate::sensor_text::sensor_text;
use crate::table::{TableContent, table_content};

/// What the items of a frame read besides their own settings.
#[derive(Debug, Clone, Copy)]
pub struct TextContext<'a> {
    /// The readings of the frame.
    pub snapshot: &'a Snapshot,
    /// The language of the user.
    pub locale: &'a Locale,
    /// The local date and time.
    pub now: DateTimeValue,
}

/// The content of an item of the text family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextContent<'a> {
    /// One text.
    Text {
        /// What to write.
        text: String,
        /// In which color.
        color: Cow<'a, str>,
    },
    /// The table of a table item.
    Table(TableContent<'a>),
}

/// The formats a new clock and a new calendar have.
const CLOCK_FORMAT: &str = "hh:mm:ss tt";
const CALENDAR_FORMAT: &str = "dd/MM/yyyy";

/// The date written with `format`, or with `fallback` when .NET refuses the format.
fn date(
    context: &TextContext<'_>,
    value: DateTimeValue,
    style: &TextStyle,
    formats: (&str, &str),
) -> String {
    let (format, fallback) = formats;
    let dates = &context.locale.dates;
    let text = format_date_time(&value, format, dates)
        .or_else(|_| format_date_time(&value, fallback, dates))
        .unwrap_or_default();
    if style.uppercase {
        to_upper(&text, &context.locale.name)
    } else {
        text
    }
}

fn clock(context: &TextContext<'_>, item: &ClockItem) -> String {
    let formats = (item.format.as_str(), CLOCK_FORMAT);
    date(context, context.now, &item.style, formats)
}

fn calendar(context: &TextContext<'_>, item: &CalendarItem) -> String {
    // `DateTime.Today` is the date at midnight.
    let today = DateTimeValue {
        hour: 0,
        minute: 0,
        second: 0,
        ticks: 0,
        ..context.now
    };
    let formats = (item.format.as_str(), CALENDAR_FORMAT);
    date(context, today, &item.style, formats)
}

/// What the item writes; `None` for the items that are not of the text family.
pub fn text_content<'a>(
    item: &'a DisplayItem,
    context: &TextContext<'_>,
) -> Option<TextContent<'a>> {
    let (snapshot, locale) = (context.snapshot, context.locale);
    let text = |text, style: &'a TextStyle| TextContent::Text {
        text,
        color: hashed(&style.color),
    };
    Some(match item {
        DisplayItem::Text(item) => text(item.base.name.clone(), &item.style),
        DisplayItem::Clock(item) => text(clock(context, item), &item.style),
        DisplayItem::Calendar(item) => text(calendar(context, item), &item.style),
        DisplayItem::Sensor(item) => TextContent::Text {
            text: sensor_text(item, snapshot, locale),
            color: sensor_color(item, snapshot),
        },
        DisplayItem::TableSensor(item) => match table_content(item, snapshot, locale) {
            Some(table) => TextContent::Table(table),
            None => text("Invalid sensor".to_owned(), &item.style),
        },
        _ => return None,
    })
}
