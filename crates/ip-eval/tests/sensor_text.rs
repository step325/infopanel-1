//! Text and color of sensor items, against what the original C# printed
//! (`tools/oracle/eval`, observed). Where the Rust differs on purpose the test says how.

mod common;

use std::collections::HashMap;

use common::{Row, binding, locale, row_snapshot, rows};
use ip_eval::{sensor_color, sensor_text};
use ip_model::{SensorItem, SensorValueType};

const TABLE: &str = include_str!("data/sensor_text.tsv");

/// Plugin texts whose comma is not a thousands separator, with what the C# makes of them:
/// numbers ten or a thousand times larger. The Rust leaves them as they are.
const COMMA_DECIMALS: [(&str, &str); 2] = [("12,5", "125"), ("0,125", "125")];

fn item(row: &Row<'_>) -> SensorItem {
    let mut binding = binding(row.text("source"));
    binding.value_type = match row.int("value_type") {
        1 => SensorValueType::Min,
        2 => SensorValueType::Max,
        3 => SensorValueType::Average,
        _ => SensorValueType::Now,
    };
    let mut item = SensorItem {
        binding,
        division_toggle: row.flag("division"),
        multiplication_modifier: row.number("mult"),
        addition_modifier: row.number("add"),
        absolute_addition: row.flag("absolute"),
        auto_scale: row.flag("auto"),
        override_precision: row.flag("over_precision"),
        precision: row.int("precision"),
        show_thousands_separator: row.flag("thousands"),
        show_unit: row.flag("show_unit"),
        separate_unit_with_space: row.flag("space"),
        show_name: row.flag("show_name"),
        override_unit: row.flag("over_unit"),
        unit: row.text("unit_text").to_owned(),
        threshold1: row.number("threshold1"),
        threshold2: row.number("threshold2"),
        threshold1_color: "#000001".to_owned(),
        threshold2_color: "#000002".to_owned(),
        ..SensorItem::default()
    };
    item.base.name = "CPU".to_owned();
    item
}

#[test]
fn text_and_color_match_the_original() {
    let rows = rows(TABLE);
    let invariant: HashMap<&str, &str> = rows
        .iter()
        .filter(|row| row.text("culture") == "invariant")
        .map(|row| (row.text("id"), row.text("out_text")))
        .collect();
    let (mut decimal_comma, mut comma_texts) = (0, 0);
    for row in &rows {
        let item = item(row);
        let snapshot = row_snapshot(row);
        let got = sensor_text(&item, &snapshot, &locale(row.text("culture")));
        let thousands = row.flag("thousands");
        let mut expected = row.text("out_text").to_owned();
        // On a comma culture the C# reads its own "12,3" back as 123. The number read
        // correctly is what the same C# writes under the invariant culture.
        let numeric = row.text("kind") == "num" && thousands && row.text("culture") == "it-IT";
        if numeric && invariant[row.text("id")].contains('.') {
            decimal_comma += usize::from(expected != invariant[row.text("id")]);
            expected = invariant[row.text("id")].to_owned();
        }
        let comma = COMMA_DECIMALS
            .iter()
            .find(|(text, _)| *text == row.text("text"));
        if let Some((text, wrong)) = comma.filter(|_| thousands && row.text("kind") == "text") {
            assert!(expected.contains(wrong), "{expected}");
            expected = expected.replacen(wrong, text, 1);
            comma_texts += 1;
        }
        assert_eq!(
            got,
            expected,
            "case {} {}",
            row.text("id"),
            row.text("culture")
        );
        let color = sensor_color(&item, &snapshot);
        assert_eq!(
            &color[color.len() - 1..],
            row.text("out_color"),
            "color of {}",
            row.text("id")
        );
    }
    assert!(
        decimal_comma > 0 && comma_texts > 0,
        "{decimal_comma} {comma_texts}"
    );
}
