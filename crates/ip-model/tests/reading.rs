//! Documents .NET did not write are read as the C# program reads them: `read_*.in.xml`
//! saved again must give the oracle's `read_*.out.xml`.
mod common;

use common::{forget, load, saved_as, text_of};
use ip_model::{DisplayItem, FileFormat, GaugeImage, read_display_items};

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

/// Observed: the image and gauge items without elements.
#[test]
fn image_elements_are_read_like_dotnet() {
    for case in ["image_no_elements", "image_both_intervals"] {
        assert_read_like_dotnet(case, items_of(case));
    }
}

/// Observed, except the color: the setters of the addresses, of the interval, of
/// `ReadOnly` and of `LayerColor`.
#[test]
fn image_setters_apply_as_in_dotnet() {
    let mut items = items_of("image_setters");
    let Some(DisplayItem::Image(first)) = items.first_mut() else {
        panic!("{items:?}");
    };
    assert_eq!(first.image.layer_color, "123456");
    first.image.layer_color = "#123456".into();
    assert_read_like_dotnet("image_setters", items);
}

/// Deduced: the Windows program reads no `RefreshIntervalSeconds` (observed, it saves
/// 0); this port reads it, as the Linux port does.
#[test]
fn the_linux_name_of_the_interval_is_read() {
    let items = items_of("image_linux_interval");
    let Some(DisplayItem::Image(image)) = items.first() else {
        panic!("{items:?}");
    };
    assert_eq!(image.image.refresh_interval, 30);
}

/// Observed, except `HttpUrl`: the program rewrites it from the sensor, the model keeps
/// the text until someone changes it.
#[test]
fn the_fixed_members_of_an_http_image_ignore_the_file() {
    let mut items = items_of("http_fixed_members");
    let Some(DisplayItem::HttpImage(http)) = items.first_mut() else {
        panic!("{items:?}");
    };
    assert_eq!(http.image.http_url.as_deref(), Some("http://old.test/"));
    http.image.http_url = None;
    assert_read_like_dotnet("http_fixed_members", items);
}

/// Observed: the images of a gauge. An element .NET ignores is kept by this port.
#[test]
fn gauge_images_are_read_like_dotnet() {
    let mut items = items_of("gauge_images");
    let Some(DisplayItem::Gauge(gauge)) = items.first_mut() else {
        panic!("{items:?}");
    };
    assert!(matches!(gauge.images.get(1), Some(GaugeImage::Opaque(o))
        if o.element().name() == "Stranger"));
    gauge.images.remove(1);
    assert_read_like_dotnet("gauge_images", items);
}

/// Observed: .NET refuses the file; here only that image stays opaque.
#[test]
fn a_bad_image_of_a_gauge_becomes_opaque() {
    assert_eq!(text_of("oracle/read_gauge_bad_image.out.xml"), "error");
    let items = load("oracle/read_gauge_bad_image.in.xml").items;
    let Some(DisplayItem::Gauge(gauge)) = items.first() else {
        panic!("{items:?}");
    };
    assert!(matches!(gauge.images.first(), Some(GaugeImage::Opaque(o)) if o.problem().is_some()));
}

/// Observed: which texts `LayerColor` takes (`Colors.cs`); a refused one keeps the
/// default.
#[test]
fn layer_colors_are_accepted_like_dotnet() {
    let table = text_of("oracle/layer_colors.tsv");
    for line in table.lines() {
        let (input, kept) = line.rsplit_once('\t').unwrap();
        let input = input.replace("\\t", "\t").replace("\\n", "\n");
        let xml = format!(
            "<ArrayOfDisplayItem xmlns:xsi=\"x\"><DisplayItem xsi:type=\"ImageDisplayItem\">\
             <LayerColor>{input}</LayerColor></DisplayItem></ArrayOfDisplayItem>"
        );
        let items = read_display_items(xml.as_bytes()).unwrap().items;
        let Some(DisplayItem::Image(image)) = items.first() else {
            panic!("{items:?}");
        };
        let expected = if kept == "accepted" {
            input.as_str()
        } else {
            "#77FFFFFF"
        };
        assert_eq!(image.image.layer_color, expected, "{line}");
    }
}
