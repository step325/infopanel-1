//! Documents .NET did not write are read as the C# program reads them: `read_*.in.xml`
//! saved again must give the oracle's `read_*.out.xml`.
mod common;

use common::{forget, load, saved_as, text_of};
use ip_model::{DisplayItem, FileFormat};

/// The items of a case, with the font the oracle gives an item that names none.
fn items_of(case: &str) -> Vec<DisplayItem> {
    let items = load(&format!("oracle/read_{case}.in.xml")).items;
    let with_font = |mut item: DisplayItem| {
        if let Some(style) = item.style_mut().filter(|style| style.font.is_empty()) {
            style.font = "Arial".into();
        }
        item
    };
    items.into_iter().map(forget).map(with_font).collect()
}

fn assert_read_like_dotnet(case: &str, items: Vec<DisplayItem>) {
    let expected = text_of(&format!("oracle/read_{case}.out.xml"));
    assert_eq!(saved_as(items, FileFormat::unix()), expected, "{case}");
}

/// Observed: missing elements, any order, the first of two duplicates, the last of
/// `_valueType` and `ValueType`.
#[test]
fn elements_are_read_like_dotnet() {
    for case in [
        "no_elements",
        "any_order",
        "duplicates",
        "value_type_last_wins",
    ] {
        assert_read_like_dotnet(case, items_of(case));
    }
}

/// Observed, except the colors: .NET adds the missing `#`, the model keeps the text.
#[test]
fn setters_apply_as_in_dotnet() {
    let mut items = items_of("setters");
    for item in &mut items {
        if let DisplayItem::Text(text) = item {
            assert_eq!(text.style.color, "abc");
            text.style.color = "#abc".into();
        }
        if let DisplayItem::Sensor(sensor) = item {
            assert_eq!(sensor.style.color, "");
            assert_eq!(sensor.threshold1_color, "FF00FF");
            sensor.style.color = "#".into();
            sensor.threshold1_color = "#FF00FF".into();
            sensor.threshold2_color = "#".into();
        }
    }
    assert_read_like_dotnet("setters", items);
}

/// Observed: white space is part of a text.
#[test]
fn white_space_is_kept() {
    let items = load("oracle/read_whitespace_text.in.xml").items;
    let Some(DisplayItem::Text(text)) = items.first() else {
        panic!("{items:?}");
    };
    assert_eq!(text.base.name, "   ");
    assert_eq!(text.style.font, "");
    assert_eq!(text.style.font_style, " a ");
}

/// Observed: .NET refuses the whole file for these; here only the item stays opaque,
/// and is written back untouched.
#[test]
fn what_dotnet_refuses_becomes_an_opaque_item() {
    for case in ["invalid_calendar", "invalid_number", "empty_number"] {
        assert_eq!(text_of(&format!("oracle/read_{case}.out.xml")), "error");
        let list = load(&format!("oracle/read_{case}.in.xml"));
        let Some(DisplayItem::Opaque(opaque)) = list.items.first() else {
            panic!("{case}: {:?}", list.items);
        };
        assert!(opaque.problem().is_some(), "{case}");
    }
}
