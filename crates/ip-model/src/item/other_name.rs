//! The refresh interval of an image, which the Linux port writes under another name.
//! Both are read; the Windows one is written, except for an item that had the Linux one
//! and has not changed.

use crate::xml::XmlElement;

const WINDOWS: &str = "RefreshInterval";
const LINUX: &str = "RefreshIntervalSeconds";

/// The Windows name of a child, when it has the Linux one and its item does not have
/// both: the program reads only its own.
pub(crate) fn windows_name(child: &XmlElement, parent: &XmlElement) -> Option<&'static str> {
    let alone = || {
        parent
            .children()
            .iter()
            .all(|other| other.name() != WINDOWS)
    };
    (child.name() == LINUX && alone()).then_some(WINDOWS)
}

/// The elements to write for an item that was read with the Linux name: under that
/// name again if nothing else differs from the file.
pub(crate) fn restore(written: Vec<XmlElement>, as_read: &[XmlElement]) -> Vec<XmlElement> {
    let renamed = |element: &XmlElement| {
        if element.name() != WINDOWS {
            return element.clone();
        }
        let attributes = element.attributes().to_vec();
        XmlElement::new(LINUX, attributes, element.content().clone())
    };
    let linux: Vec<XmlElement> = written.iter().map(renamed).collect();
    if linux == as_read { linux } else { written }
}
