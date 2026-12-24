//! Whole documents: what is refused, and what the reader tolerates.
mod common;

use common::{case_items, load, saved_as, text_of};
use ip_model::{DisplayItem, FileFormat, ModelError, read_display_items, write_display_items};

const ROOT: &str = "<ArrayOfDisplayItem xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">";

fn read(text: &str) -> Result<Vec<DisplayItem>, ModelError> {
    read_display_items(text.as_bytes()).map(|list| list.items)
}

/// Deduced: a damaged file is an error, never an empty list.
#[test]
fn a_damaged_document_is_an_error() {
    let deep = "<a>".repeat(200);
    let damaged = [
        "",
        "   ",
        "<ArrayOfDisplayItem>",
        "<ArrayOfDisplayItem><DisplayItem></ArrayOfDisplayItem>",
        "<ArrayOfProfile />",
        "<ArrayOfDisplayItem /><ArrayOfDisplayItem />",
        "<ArrayOfDisplayItem /> text",
        "<ArrayOfDisplayItem>&unknown;</ArrayOfDisplayItem>",
        "<!DOCTYPE a [<!ENTITY e \"x\">]><ArrayOfDisplayItem />",
        deep.as_str(),
    ];
    for text in damaged {
        assert!(read(text).is_err(), "{text}");
    }
    assert!(read_display_items(&[0xFF, 0xFE, 0x3C, 0x00]).is_err());
}

/// Deduced: no BOM, no declaration, one line, references and CDATA.
#[test]
fn other_spellings_of_the_same_document_are_read() {
    let text = format!(
        "{ROOT}<!-- note --><DisplayItem xsi:type='TextDisplayItem'><Name>a&#x41;&#66;\
         <![CDATA[<c>]]>&apos;&quot;</Name></DisplayItem></ArrayOfDisplayItem>\n"
    );
    let items = read(&text).unwrap();
    assert_eq!(items[0].base().unwrap().name, "aAB<c>'\"");
}

/// Deduced: a list that gained an item still declares the `xsi` prefix.
#[test]
fn the_type_prefix_is_always_declared() {
    let list = read_display_items(b"<ArrayOfDisplayItem />").unwrap();
    assert!(list.items.is_empty());
    let text = saved_as(vec![DisplayItem::Text(Default::default())], list.format);
    assert!(text.contains("xmlns:xsi="), "{text}");
}

/// Observed (`read_prefix.*`): .NET follows the namespace of `type` and `nil`, not
/// their prefix.
#[test]
fn the_type_is_found_under_any_prefix() {
    let items = case_items("prefix");
    assert!(matches!(&items[0], DisplayItem::Text(text) if text.base.name == "a"));
    assert!(matches!(&items[1], DisplayItem::Graph(graph)
        if graph.chart.threshold.is_none() && graph.chart.threshold2 == Some(5.0)));
}

/// Observed: what is written here is read by .NET as the original is.
#[test]
fn the_prefixes_of_the_root_stay_declared() {
    let written = write_display_items(&load("oracle/read_prefix.in.xml"));
    let expected = text_of("oracle/read_prefix_rewritten.in.xml");
    assert_eq!(String::from_utf8_lossy(&written), expected);
    let original = text_of("oracle/read_prefix.out.xml");
    assert_eq!(text_of("oracle/read_prefix_rewritten.out.xml"), original);
}

/// Deduced: the declarations of the root are added to, never replaced, and a prefix
/// bound to another namespace is not `xsi`. A declaration may sit on the item itself.
#[test]
fn other_namespaces_are_kept() {
    let source = "<ArrayOfDisplayItem xmlns:i=\"urn:other\">\
        <DisplayItem i:type=\"TextDisplayItem\"><i:Extra /></DisplayItem>\
        <DisplayItem xmlns:q=\"http://www.w3.org/2001/XMLSchema-instance\" \
        q:type=\"FutureDisplayItem\" /></ArrayOfDisplayItem>";
    let list = read_display_items(source.as_bytes()).unwrap();
    assert!(matches!(&list.items[0], DisplayItem::Opaque(o) if o.type_name().is_none()));
    assert!(matches!(&list.items[1], DisplayItem::Opaque(o)
        if o.type_name() == Some("FutureDisplayItem")));
    let written = String::from_utf8(write_display_items(&list)).unwrap();
    let root = "<ArrayOfDisplayItem xmlns:i=\"urn:other\" \
        xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" \
        xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\">";
    assert!(written.contains(root), "{written}");
}

/// Observed: a new list is written as .NET writes an empty one.
#[test]
fn a_new_list_has_the_dotnet_header() {
    let list = ip_model::DisplayItems {
        items: Vec::new(),
        format: FileFormat::windows(),
    };
    assert_eq!(
        write_display_items(&list),
        common::data("oracle/empty_list.xml")
    );
}
