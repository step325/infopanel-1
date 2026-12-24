//! Whole documents: what is refused, and what the reader tolerates.
mod common;

use common::saved_as;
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
