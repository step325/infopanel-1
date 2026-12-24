//! What the model does not know is kept, also after the items change.
mod common;

use common::{assert_kept, case_items, load, saved_as, text_of};
use ip_model::{DisplayItem, FileFormat, SensorType, SensorValueType, ShapeType};

fn lines_of(items: Vec<DisplayItem>) -> Vec<String> {
    let text = saved_as(items, FileFormat::unix());
    text.lines().map(|line| line.trim().to_owned()).collect()
}

/// Observed input (the oracle's `unknown.xml`); the handling is a choice of this port.
#[test]
fn unknown_values_and_types_are_kept() {
    let items = load("oracle/unknown.xml").items;
    let Some(DisplayItem::Sensor(sensor)) = items.get(2) else {
        panic!("{items:?}");
    };
    assert_eq!(
        sensor.binding.sensor_type,
        SensorType::Unknown("Quantum".into())
    );
    assert_eq!(
        sensor.binding.value_type,
        SensorValueType::Unknown("MEDIAN".into())
    );
    assert!(matches!(&items[1], DisplayItem::Opaque(o)
        if o.type_name() == Some("FutureDisplayItem") && o.problem().is_none()));
    assert!(matches!(&items[3], DisplayItem::Opaque(o) if o.element().name() == "Stranger"));
}

/// Deduced: where a property that was absent goes, and that the rest does not move.
#[test]
fn a_changed_property_is_added_in_its_place() {
    let mut list = load("oracle/unknown.xml");
    let Some(DisplayItem::Text(text)) = list.items.first_mut() else {
        panic!("{:?}", list.items);
    };
    text.base.x = 5;
    text.style.glow_enabled = true;
    let lines = lines_of(list.items);
    let position = |start: &str| lines.iter().position(|l| l.starts_with(start));
    let order = [
        "<Before>",
        "<Name>",
        "<Binding",
        "</Binding>",
        "<Hidden>",
        "<X>5<",
        "<GlowEnabled>true<",
        "<SensorType>Hwmon<",
    ];
    let found: Vec<_> = order.iter().map(|start| position(start)).collect();
    assert!(
        found.iter().all(Option::is_some) && found.is_sorted(),
        "{lines:?}"
    );
    assert_eq!(
        position("<Y>"),
        None,
        "a default that was absent stays absent"
    );
}

/// Deduced: a property set back to its default is still written where it was.
#[test]
fn a_property_read_from_the_file_stays_when_it_returns_to_default() {
    let mut list = load("oracle/sensor_custom.xml");
    let Some(DisplayItem::Sensor(sensor)) = list.items.first_mut() else {
        panic!("{:?}", list.items);
    };
    sensor.show_unit = true;
    let lines = lines_of(list.items);
    assert!(lines.contains(&"<ShowUnit>true</ShowUnit>".to_owned()));
}

/// Deduced: attributes the model does not know stay on the item and on its
/// properties, a local namespace declaration among them.
#[test]
fn unknown_attributes_are_kept() {
    let head = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<ArrayOfDisplayItem \
        xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" \
        xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\">\n";
    let items = [
        "  <DisplayItem xsi:type=\"TextDisplayItem\" version=\"2\" xmlns:e=\"urn:e\">",
        "    <Name lang=\"it\">a</Name>",
        "    <e:Extra />",
        "  </DisplayItem>",
        "  <DisplayItem xsi:type=\"GraphDisplayItem\">",
        "    <Threshold xsi:nil=\"true\" why=\"x\" />",
        "  </DisplayItem>",
        "  <DisplayItem xsi:type=\"GaugeDisplayItem\">",
        "    <Images a=\"1\">",
        "      <ImageDisplayItem>",
        "        <FilePath b=\"2\">c.png</FilePath>",
        "      </ImageDisplayItem>",
        "    </Images>",
        "  </DisplayItem>",
        "</ArrayOfDisplayItem>",
    ];
    assert_kept(&format!("{head}{}", items.join("\n")));
}

/// Deduced from the Linux sources: its extra block sits between `EntryId` and
/// `LibreSensorId` and must stay there.
#[test]
fn the_linux_sensor_identity_stays_where_it_was() {
    let identity = "<HardwareSensorIdentity>\n      <ChipName>k10temp</ChipName>\n    </HardwareSensorIdentity>";
    let source = text_of("oracle/sensor_default.xml")
        .replace("\r\n", "\n")
        .replace(
            "<EntryId>0</EntryId>\n",
            &format!("<EntryId>0</EntryId>\n    {identity}\n"),
        );
    let list = ip_model::read_display_items(source.as_bytes()).unwrap();
    let written = ip_model::write_display_items(&list);
    assert_eq!(String::from_utf8(written).unwrap(), source);
}

/// Deduced: a calendar format .NET refuses is never written.
#[test]
fn a_refused_calendar_format_is_not_written() {
    let mut list = load("oracle/calendar_custom.xml");
    let Some(DisplayItem::Calendar(calendar)) = list.items.first_mut() else {
        panic!("{:?}", list.items);
    };
    calendar.format = "\\".into();
    assert!(lines_of(list.items).contains(&"<Format>dd/MM/yyyy</Format>".to_owned()));
}

/// Deduced: characters XML 1.0 forbids would make .NET fail; they are dropped.
#[test]
fn forbidden_characters_are_not_written() {
    let mut list = load("oracle/text_default.xml");
    let Some(DisplayItem::Text(text)) = list.items.first_mut() else {
        panic!("{:?}", list.items);
    };
    text.base.name = "a\u{0}b\u{1}c\u{b}d\u{ffff}e".into();
    assert!(lines_of(list.items).contains(&"<Name>abcde</Name>".to_owned()));
}

/// Observed input: .NET refuses the file for a shape it does not know; this port keeps
/// the name.
#[test]
fn an_unknown_shape_is_kept() {
    let items = case_items("unknown_shape");
    let Some(DisplayItem::Shape(shape)) = items.first() else {
        panic!("{items:?}");
    };
    assert_eq!(shape.shape_type, ShapeType::Unknown("Blob".into()));
    assert!(lines_of(items).contains(&"<Type>Blob</Type>".to_owned()));
}

/// Deduced from the Linux sources: its charts have no thresholds, no remote index and
/// none of them is added.
#[test]
fn a_chart_without_the_windows_only_elements_is_kept() {
    let source = text_of("oracle/bar_default.xml");
    let linux: String = source
        .split_inclusive('\n')
        .filter(|line| !line.contains("<Threshold") && !line.contains("<HwInfoRemoteIndex"))
        .collect();
    assert_ne!(linux, source);
    assert_kept(&linux);
}
