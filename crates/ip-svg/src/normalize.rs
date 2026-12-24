//! From the file to the plain document Skia draws, and the size the file has.

use std::borrow::Cow;
use std::sync::Arc;
use std::thread;

use usvg::roxmltree::{Document, ParsingOptions};
use usvg::{Group, ImageHrefResolver, ImageKind, Node, Options, Tree, WriteOptions};

use super::root::Root;
use super::{LARGEST, Plain, encoding, fonts, ignored, patterns, size, splice};

/// `usvg` goes down one call per level, to 1024 levels: more than the stack of the
/// drawing thread takes, so it runs on a thread of its own.
const STACK: usize = 32 * 1024 * 1024;
/// The deepest document handed to Skia, which draws it on the drawing thread.
const DEEPEST: usize = 256;

/// A raster picture carried by the document itself, by its type or by its first bytes.
/// `usvg` would also read an SVG there, and that goes through none of what is done here.
fn raster(mime: &str, data: Arc<Vec<u8>>) -> Option<ImageKind> {
    let starts = |mark: &[u8]| data.starts_with(mark);
    let mime = match mime {
        // What an address that names no type counts as.
        "text/plain" if starts(b"\xFF\xD8\xFF") => "image/jpeg",
        "text/plain" if starts(b"\x89PNG\r\n\x1a\n") => "image/png",
        "text/plain" if starts(b"GIF87a") || starts(b"GIF89a") => "image/gif",
        "text/plain" if starts(b"RIFF") && data.get(8..12) == Some(b"WEBP") => "image/webp",
        other => other,
    };
    match mime {
        "image/jpg" | "image/jpeg" => Some(ImageKind::JPEG(data)),
        "image/png" => Some(ImageKind::PNG(data)),
        "image/gif" => Some(ImageKind::GIF(data)),
        "image/webp" => Some(ImageKind::WEBP(data)),
        _ => None,
    }
}

/// Data carried by the document itself is read; a path or an address is not.
fn options() -> Options<'static> {
    Options {
        image_href_resolver: ImageHrefResolver {
            resolve_data: Box::new(|mime, data, _| raster(mime, data)),
            resolve_string: Box::new(|_, _| None),
        },
        ..Options::default()
    }
}

pub(crate) fn normalize(bytes: &[u8]) -> Result<Plain, String> {
    thread::scope(|scope| {
        let thread = thread::Builder::new().stack_size(STACK);
        let reading = thread.spawn_scoped(scope, || read(bytes));
        let reading = reading.map_err(|error| error.to_string())?;
        // A panic of the parser loses the picture, not the program.
        reading.join().map_err(|_| "the SVG cannot be read")?
    })
}

/// Whether no element is more than `left` groups down.
fn shallow(group: &Group, left: usize) -> bool {
    group.children().iter().all(|node| match node {
        Node::Group(inner) => left > 0 && shallow(inner, left - 1),
        _ => true,
    })
}

fn parse_xml(text: &str) -> Result<Document<'_>, String> {
    let parsing = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    Document::parse_with_options(text, parsing).map_err(|error| error.to_string())
}

/// The text `usvg` is given, without what `Svg.Skia` does not read.
fn prepared(text: &str) -> Result<Cow<'_, str>, String> {
    let document = parse_xml(text)?;
    Ok(splice(text, ignored::changes(&document)))
}

fn read(bytes: &[u8]) -> Result<Plain, String> {
    let original = encoding::text(bytes)?;
    let text = prepared(&original)?;
    let document = parse_xml(&text)?;
    let root = Root::read(&document);
    let mut options = options();
    let text_inside = |node: usvg::roxmltree::Node| node.tag_name().name() == "text";
    if document.descendants().any(text_inside) {
        fonts::add(&mut options);
    }
    let parse = |sides| {
        let sized = root.rewrite(&text, sides);
        Tree::from_str(&sized, &options).map_err(|error| error.to_string())
    };
    let mut tree = parse(root.sides)?;
    let size = size::natural(&tree, root.sides);
    // A side taken from the content is also what percentages are then drawn against.
    let complete = root.sides.0.is_some() && root.sides.1.is_some();
    if !complete && size.0 > 0 && size.1 > 0 && text.contains('%') {
        tree = parse((Some(size.0 as f32), Some(size.1 as f32)))?;
    }
    if !shallow(tree.root(), DEEPEST) {
        return Err("the SVG is nested too deeply".to_owned());
    }
    // References repeated in references make a small file into a huge drawing.
    let document = tree.to_string(&WriteOptions::default());
    if document.len() > LARGEST {
        return Err("the SVG draws too much".to_owned());
    }
    let document = if root.blank {
        "<svg xmlns=\"http://www.w3.org/2000/svg\"/>".to_owned()
    } else {
        patterns::anchor(document)?
    };
    Ok(Plain {
        canvas: (tree.size().width(), tree.size().height()),
        size,
        document,
    })
}
