//! The text every item of the text family shows. Dates and `Uppercase` are compared with
//! the original C# (`tools/oracle/eval`, observed).

mod common;

use common::{binding, locale, publish, rows, table};
use ip_dotnet::{DateTimeValue, DayOfWeek};
use ip_eval::{Locale, TextContent, TextContext, http_image_address, text_content};
use ip_model::{
    CalendarItem, ClockItem, DisplayItem, HttpImageItem, ImageItem, TableSensorItem, TextItem,
};
use ip_sensors::{Snapshot, Value};

const DATES: &str = include_str!("data/dates.tsv");

/// Thursday 24 December 2026, 15:04:09.123, as in the oracle.
const NOW: DateTimeValue = DateTimeValue {
    year: 2026,
    month: 12,
    day: 24,
    hour: 15,
    minute: 4,
    second: 9,
    ticks: 1_230_000,
    day_of_week: DayOfWeek::Thursday,
    offset_minutes: 60,
};

fn shown(item: &DisplayItem, snapshot: &Snapshot, locale: &Locale) -> Option<(String, String)> {
    let context = TextContext {
        snapshot,
        locale,
        now: NOW,
    };
    match text_content(item, &context)? {
        TextContent::Text { text, color } => Some((text, color.into_owned())),
        TextContent::Table(table) => Some(("table".to_owned(), table.color.into_owned())),
    }
}

#[test]
fn clocks_and_calendars_match_the_original() {
    let snapshot = publish("hwinfo", "", None);
    for row in rows(DATES) {
        let format = row.text("format").to_owned();
        let item = if row.text("kind") == "clock" {
            let mut item = ClockItem {
                format,
                ..ClockItem::default()
            };
            item.style.uppercase = row.flag("uppercase");
            DisplayItem::Clock(item)
        } else {
            let mut item = CalendarItem {
                format,
                ..CalendarItem::default()
            };
            item.style.uppercase = row.flag("uppercase");
            DisplayItem::Calendar(item)
        };
        let (text, _) = shown(&item, &snapshot, &locale(row.text("culture"))).unwrap();
        // The oracle runs on ICU 78, whose standard patterns put a narrow no-break space
        // before AM and PM; the presets follow the ICU 72.1 that Microsoft ships.
        let expected = row.text("out").replace('\u{202f}', " ");
        assert_eq!(
            text,
            expected,
            "{} {}",
            row.text("kind"),
            row.text("format")
        );
    }
}

/// Deduced from the C#: the text item shows its name, and ignores `Uppercase`.
#[test]
fn a_text_item_shows_its_name() {
    let mut item = TextItem::default();
    item.base.name = "Cpu".to_owned();
    item.style.uppercase = true;
    item.style.color = "112233".to_owned();
    let snapshot = publish("hwinfo", "", None);
    let got = shown(&DisplayItem::Text(item), &snapshot, &Locale::INVARIANT);
    assert_eq!(got, Some(("Cpu".to_owned(), "#112233".to_owned())));
}

#[test]
fn a_table_item_without_a_table_says_invalid_sensor() {
    let item = DisplayItem::TableSensor(TableSensorItem {
        plugin_sensor_id: "s".to_owned(),
        ..TableSensorItem::default()
    });
    let missing = publish("plugin", "", Some(Value::Text("x".into())));
    let got = shown(&item, &missing, &Locale::INVARIANT);
    assert_eq!(got.unwrap().0, "Invalid sensor");
    let present = publish("plugin", "", Some(table(1, &["t:a"])));
    let got = shown(&item, &present, &Locale::INVARIANT);
    assert_eq!(got.unwrap(), ("table".to_owned(), "#000000".to_owned()));
}

#[test]
fn an_item_without_text_has_none() {
    let snapshot = publish("hwinfo", "", None);
    let image = DisplayItem::Image(ImageItem::default());
    assert_eq!(shown(&image, &snapshot, &Locale::INVARIANT), None);
}

/// Deduced from `HttpImageDisplayItem.CalculatedPath`: the address is the text of the sensor.
#[test]
fn the_address_of_an_http_image_is_the_text_of_its_sensor() {
    let item = HttpImageItem {
        binding: binding("plugin"),
        ..HttpImageItem::default()
    };
    let text = publish("plugin", "", Some(Value::Text("http://a/b.png".into())));
    let address = http_image_address(&item, &text, &Locale::INVARIANT);
    assert_eq!(address.as_deref(), Some("http://a/b.png"));
    let number = publish("plugin", "", Some(common::measure(0.0, 0.0, None, 1.0)));
    assert_eq!(http_image_address(&item, &number, &Locale::INVARIANT), None);
}
