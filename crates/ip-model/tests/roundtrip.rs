//! A file written by .NET, read and written back untouched, is the same byte for byte.
mod common;

use std::collections::HashSet;
use std::mem::discriminant;

use common::{data, load};
use ip_model::{DisplayItem, write_display_items};

fn assert_identical(name: &str) {
    let written = write_display_items(&load(name));
    let expected = data(name);
    assert!(
        written == expected,
        "{name}\nwritten:\n{}\nexpected:\n{}",
        String::from_utf8_lossy(&written),
        String::from_utf8_lossy(&expected)
    );
}

/// Observed: a file of the Linux port, which lacks the newer elements.
#[test]
fn the_linux_sample_is_kept_byte_for_byte() {
    assert_identical("displayitems.xml");
    let items = load("displayitems.xml").items;
    assert!(matches!(items[0], DisplayItem::Text(_)));
    assert!(matches!(items[1], DisplayItem::Text(_)));
    assert!(
        matches!(&items[2], DisplayItem::Gauge(g) if g.base.name == "Pin 5" && g.images.is_empty())
    );
}

/// Observed: oracle files, both newline styles.
#[test]
fn oracle_files_are_kept_byte_for_byte() {
    for kind in ["text", "sensor", "clock", "calendar", "table"] {
        assert_identical(&format!("oracle/{kind}_default.xml"));
        assert_identical(&format!("oracle/{kind}_custom.xml"));
    }
    for kind in ["image", "http", "sensor_image", "gauge"] {
        assert_identical(&format!("oracle/{kind}_default.xml"));
        assert_identical(&format!("oracle/{kind}_custom.xml"));
    }
    for name in [
        "image_empty_texts",
        "http_plugin_image",
        "gauge_derived_images",
    ] {
        assert_identical(&format!("oracle/{name}.xml"));
    }
    for name in ["escaping", "escaping_lf", "empty_list", "unknown"] {
        assert_identical(&format!("oracle/{name}.xml"));
    }
}

/// Observed: the charts, the shape, the guide, the group, and a file holding every
/// type of the program with nested groups.
#[test]
fn chart_shape_guide_and_group_files_are_kept_byte_for_byte() {
    for kind in ["graph", "bar", "donut", "shape", "guide", "group"] {
        assert_identical(&format!("oracle/{kind}_default.xml"));
        assert_identical(&format!("oracle/{kind}_custom.xml"));
    }
    assert_identical("oracle/every_type.xml");
}

/// The items and, after each group, what it holds.
fn all<'a>(items: &'a [DisplayItem], found: &mut Vec<&'a DisplayItem>) {
    for item in items {
        found.push(item);
        if let DisplayItem::Group(group) = item {
            all(&group.items, found);
        }
    }
}

/// Observed: no type of the program is left opaque, and normalizing what the program
/// saved changes nothing.
#[test]
fn no_type_of_the_program_stays_opaque() {
    let mut list = load("oracle/every_type.xml");
    let mut found = Vec::new();
    all(&list.items, &mut found);
    let types: HashSet<_> = found.iter().map(|item| discriminant(*item)).collect();
    assert_eq!(types.len(), 15);
    assert!(!found.iter().any(|i| matches!(i, DisplayItem::Opaque(_))));
    list.normalize();
    let written = write_display_items(&list);
    assert_eq!(written, data("oracle/every_type.xml"));
}

/// Observed: what `XmlWriter` does to newlines and special characters.
#[test]
fn texts_are_read_back_as_dotnet_reads_them() {
    let names: Vec<String> = load("oracle/escaping.xml")
        .items
        .iter()
        .filter_map(|item| item.base().map(|base| base.name.clone()))
        .collect();
    let expected = [
        "a & b < c > d \" e ' f",
        "line\nfeed",
        "crlf\nend",
        "lone\nreturn",
        "tab\there",
        "  padded  ",
        "   ",
        "",
        "é ° € 中 \u{1F600}",
        "\u{7f}\u{85}\u{9f}\u{2028}\u{feff}\u{fffd}",
        "]]>",
        // The name was null, so the element is absent and the default applies.
        "DisplayItem",
    ];
    assert_eq!(names, expected);
}
