//! From the file to the tree that is drawn, and the size the file has.

use std::borrow::Cow;
use std::sync::Arc;

use resvg::usvg::roxmltree::{self, ParsingOptions};
use resvg::usvg::{ImageHrefResolver, ImageKind, Options, Resolvers, Tree};

use super::root::Root;
use super::{encoding, fonts, ignored, size, splice};

/// A file ready to be drawn.
pub(crate) struct Document {
    pub(crate) tree: Tree,
    /// The natural size of the picture.
    pub(crate) natural: (i32, i32),
    /// Nothing of the picture is to be drawn.
    pub(crate) blank: bool,
    /// Nothing is drawn beyond the box.
    pub(crate) clipped: bool,
}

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
fn images() -> ImageHrefResolver<'static> {
    ImageHrefResolver {
        resolve_data: Box::new(|mime, data, _, _| raster(mime, data)),
        resolve_string: Box::new(|_, _, _| None),
    }
}

fn parse_xml(text: &str) -> Result<roxmltree::Document<'_>, String> {
    let parsing = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    roxmltree::Document::parse_with_options(text, parsing).map_err(|error| error.to_string())
}

/// The text `usvg` is given, without what `Svg.Skia` does not read.
fn prepared(text: &str) -> Result<Cow<'_, str>, String> {
    let document = parse_xml(text)?;
    Ok(splice(text, ignored::changes(&document)))
}

pub(crate) fn read(bytes: &[u8]) -> Result<Document, String> {
    let original = encoding::text(bytes)?;
    let text = prepared(&original)?;
    let document = parse_xml(&text)?;
    let root = Root::read(&document);
    let mut options = Options::default();
    let text_inside = |node: roxmltree::Node| node.tag_name().name() == "text";
    let has_text = document.descendants().any(text_inside);
    let system = has_text.then(|| fonts::system(&mut options));
    let mut resolvers = Resolvers {
        image_href: images(),
        ..Resolvers::default()
    };
    if let Some(system) = &system {
        resolvers.font = system;
    }
    let parse = |sides| {
        let sized = root.rewrite(&text, sides);
        Tree::from_str(&sized, &options, &resolvers).map_err(|error| error.to_string())
    };
    let mut tree = parse(root.sides)?;
    let natural = size::natural(&tree, root.sides);
    // A side taken from the content is also what percentages are then drawn against.
    let complete = root.sides.0.is_some() && root.sides.1.is_some();
    if !complete && natural.0 > 0 && natural.1 > 0 && text.contains('%') {
        tree = parse((Some(natural.0 as f32), Some(natural.1 as f32)))?;
    }
    Ok(Document {
        tree,
        natural,
        blank: root.blank,
        clipped: root.clipped,
    })
}
