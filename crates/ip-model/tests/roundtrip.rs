//! A file written by .NET, read and written back untouched, is the same byte for byte.
mod common;

use common::{data, load};
use ip_model::{DisplayItem, write_display_items};

fn assert_identical(name: &str) {
    let written = write_display_items(&load(name));
    assert_eq!(
        String::from_utf8_lossy(&written),
        String::from_utf8_lossy(&data(name)),
        "{name}"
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
