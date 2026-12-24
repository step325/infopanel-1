//! From the file to the plain document Skia draws, and the size the file has.

use std::thread;

use usvg::roxmltree::{Document, ParsingOptions};
use usvg::{Group, ImageHrefResolver, Node, Options, Tree, WriteOptions};

use super::{LARGEST, fonts, size};

/// `usvg` goes down one call per level, to 1024 levels: more than the stack of the
/// drawing thread takes, so it runs on a thread of its own.
const STACK: usize = 32 * 1024 * 1024;
/// The deepest document handed to Skia, which draws it on the drawing thread.
const DEEPEST: usize = 256;

/// A document with nothing left to resolve.
pub(super) struct Plain {
    pub(super) document: String,
    /// Width and height of its root, against which Skia draws it.
    pub(super) canvas: (f32, f32),
    /// The natural size of the picture.
    pub(super) size: (i32, i32),
}

/// Data carried by the document itself is read; a path or an address is not.
fn options() -> Options<'static> {
    Options {
        image_href_resolver: ImageHrefResolver {
            resolve_data: ImageHrefResolver::default_data_resolver(),
            resolve_string: Box::new(|_, _| None),
        },
        ..Options::default()
    }
}

pub(super) fn normalize(bytes: &[u8]) -> Result<Plain, String> {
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

fn read(bytes: &[u8]) -> Result<Plain, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "the SVG is not UTF-8")?;
    let text = text.trim_start_matches('\u{feff}');
    let parsing = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    let document = Document::parse_with_options(text, parsing);
    let document = document.map_err(|error| error.to_string())?;
    let root = size::Root::read(&document);
    let mut options = options();
    let text_inside = |node: usvg::roxmltree::Node| node.tag_name().name() == "text";
    if document.descendants().any(text_inside) {
        fonts::add(&mut options);
    }
    let parse = |sides| {
        let sized = root.rewrite(text, sides);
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
    Ok(Plain {
        canvas: (tree.size().width(), tree.size().height()),
        size,
        document,
    })
}
