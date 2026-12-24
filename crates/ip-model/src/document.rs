//! The frame every file of the program shares, and `profiles/{guid}.xml`: the list of
//! the display items of a profile.

use crate::xml::{XSI, XmlContent, XmlElement, emit, parse};
use crate::{DisplayItem, ModelError};

const ROOT: &str = "ArrayOfDisplayItem";
const BOM: &str = "\u{feff}";
const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>";
const NAMESPACES: [(&str, &str); 2] = [
    ("xmlns:xsi", XSI),
    ("xmlns:xsd", "http://www.w3.org/2001/XMLSchema"),
];

/// The line end of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Newline {
    /// `\n`, as the Linux port writes.
    Lf,
    /// `\r\n`, as .NET writes on Windows.
    CrLf,
}

/// How a file was written, so that it can be written the same way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFormat {
    /// Whether the file starts with a byte order mark.
    pub bom: bool,
    /// Line end between elements and inside texts.
    pub newline: Newline,
    root_attributes: Vec<(String, String)>,
}

impl FileFormat {
    /// What the C# program writes on Windows.
    pub fn windows() -> Self {
        Self::with(Newline::CrLf)
    }

    /// What the Linux port writes.
    pub fn unix() -> Self {
        Self::with(Newline::Lf)
    }

    fn with(newline: Newline) -> Self {
        let owned = |(name, value): (&str, &str)| (name.to_owned(), value.to_owned());
        Self {
            bom: true,
            newline,
            root_attributes: NAMESPACES.into_iter().map(owned).collect(),
        }
    }
}

impl Default for FileFormat {
    /// The format of the platform the program runs on.
    fn default() -> Self {
        if cfg!(windows) {
            Self::windows()
        } else {
            Self::unix()
        }
    }
}

/// The display items of a profile, in drawing order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DisplayItems {
    /// The items: the first is drawn at the bottom.
    pub items: Vec<DisplayItem>,
    /// How to write the file.
    pub format: FileFormat,
}

/// Reads a `profiles/{guid}.xml` file.
///
/// An item that cannot be understood is kept as it is; an error means the document as a
/// whole is damaged, and is never to be taken for an empty list.
pub fn read_display_items(bytes: &[u8]) -> Result<DisplayItems, ModelError> {
    let (root, format) = read_root(bytes, ROOT)?;
    let children = root.children().iter();
    Ok(DisplayItems {
        items: children.map(DisplayItem::from_element).collect(),
        format,
    })
}

/// Writes the file as `XmlSerializer` does.
pub fn write_display_items(list: &DisplayItems) -> Vec<u8> {
    let children = list.items.iter().map(DisplayItem::to_element).collect();
    write_root(ROOT, XmlContent::Elements(children), &list.format)
}

/// Parses a document whose root must be called `expected`.
pub(crate) fn read_root(
    bytes: &[u8],
    expected: &str,
) -> Result<(XmlElement, FileFormat), ModelError> {
    let text = std::str::from_utf8(bytes).map_err(|_| ModelError::NotUtf8)?;
    let body = text.strip_prefix(BOM).unwrap_or(text);
    let first_line = body.split_once('\n').map_or("", |(line, _)| line);
    let newline = if first_line.ends_with('\r') {
        Newline::CrLf
    } else {
        Newline::Lf
    };
    // The line end normalisation of every XML reader.
    let root = parse(&body.replace("\r\n", "\n").replace('\r', "\n"))?;
    if root.name() != expected {
        return Err(ModelError::WrongRoot(root.name().to_owned()));
    }
    let format = FileFormat {
        bom: body.len() != text.len(),
        newline,
        root_attributes: root.attributes().to_vec(),
    };
    Ok((root, format))
}

/// The attributes of a root, with the namespaces the content may use added when `xsi`
/// is not among them.
fn declared(mut attributes: Vec<(String, String)>) -> Vec<(String, String)> {
    let has = |attributes: &[(String, String)], name| attributes.iter().any(|(k, _)| k == name);
    if !has(&attributes, NAMESPACES[0].0) {
        for (name, value) in NAMESPACES {
            if !has(&attributes, name) {
                attributes.push((name.to_owned(), value.to_owned()));
            }
        }
    }
    attributes
}

/// Writes a document with its declaration and the namespaces of its root.
pub(crate) fn write_root(name: &str, content: XmlContent, format: &FileFormat) -> Vec<u8> {
    let newline = match format.newline {
        Newline::Lf => "\n",
        Newline::CrLf => "\r\n",
    };
    let attributes = declared(format.root_attributes.clone());
    let root = XmlElement::new(name, attributes, content);
    let mut out = String::new();
    if format.bom {
        out.push_str(BOM);
    }
    out.push_str(DECLARATION);
    out.push_str(newline);
    emit(&root, newline, &mut out);
    out.into_bytes()
}
