//! Skia parses and draws the resolved document on the drawing thread, one call inside
//! the other at each level: the deepest one `ip_svg` lets through must fit a small stack.

use std::process::{Command, Stdio};
use std::thread;

use ip_svg::{Plain, Reader};
use skia_safe::surfaces;

use super::Drawing;
use crate::image::helper_path;

/// Half of what a thread of Rust gets by itself.
const STACK: usize = 1024 * 1024;
const RECT: &str = "<rect width=\"20\" height=\"20\" fill=\"#ffffff\"";

fn document(body: &str) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"20\" height=\"20\">{body}</svg>")
}

/// The variable that names the document the child process is to draw.
const DOCUMENT: &str = "IP_RENDER_DRAW_SVG";

/// Parses and draws on a thread of its own, and tells whether the middle was painted.
fn painted(document: String) -> bool {
    let thread = thread::Builder::new().stack_size(STACK);
    let drawing = thread.spawn(move || {
        let plain = Plain {
            document,
            canvas: (20.0, 20.0),
            size: (20, 20),
        };
        let drawing = Drawing::new(&plain).unwrap();
        let mut surface = surfaces::raster_n32_premul((20, 20)).unwrap();
        drawing.draw(surface.canvas(), 0, 0, (20, 20), 0);
        let pixmap = surface.canvas().peek_pixels().unwrap();
        pixmap.get_color((10, 10)).a() > 0
    });
    drawing.unwrap().join().unwrap()
}

/// The child of [`drawn`]: it does nothing when run with the other tests.
#[test]
fn draws_the_document_it_is_given() {
    if let Ok(file) = std::env::var(DOCUMENT) {
        assert!(painted(std::fs::read_to_string(file).unwrap()));
    }
}

/// Draws in a process of its own: an exhausted stack then fails one test, and no thread
/// has ended there whose larger stack the drawing thread could be given (glibc keeps
/// them and hands them out again).
fn drawn(name: &str, plain: &Plain) -> bool {
    let file = std::env::temp_dir().join(format!("ip-render-{name}-{}.svg", std::process::id()));
    std::fs::write(&file, &plain.document).unwrap();
    let status = Command::new(std::env::current_exe().unwrap())
        .args([
            "image::svg::tests::draws_the_document_it_is_given",
            "--exact",
        ])
        .env(DOCUMENT, &file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    std::fs::remove_file(&file).unwrap();
    status.success()
}

/// The longest chain of `body` that `ip_svg` accepts, read.
fn deepest(body: impl Fn(usize) -> String) -> (usize, Plain) {
    let reader = Reader::new(helper_path::svg_reader());
    let read = |links| reader.read(document(&body(links)).as_bytes());
    let (mut least, mut most) = (1, 1000);
    while most - least > 1 {
        let middle = usize::midpoint(least, most);
        match read(middle) {
            Ok(_) => least = middle,
            Err(reason) => {
                assert!(reason.contains("nested too deeply"), "{reason}");
                most = middle;
            }
        }
    }
    (least, read(least).unwrap())
}

#[test]
fn the_deepest_groups_accepted_are_drawn_on_a_small_stack() {
    let (links, plain) = deepest(|links| {
        let open = "<g opacity=\"0.999\">".repeat(links);
        format!("{open}{RECT}/>{}", "</g>".repeat(links))
    });
    assert_eq!(links, 256);
    assert!(drawn("groups", &plain));
}

/// Clip paths, or patterns, each used inside the next.
fn chain(kind: &str, links: usize) -> String {
    let (open, attribute) = match kind {
        "clipPath" => ("", "clip-path"),
        _ => (
            "patternUnits=\"userSpaceOnUse\" width=\"20\" height=\"20\"",
            "fill",
        ),
    };
    let used = |link: usize| {
        let rect = RECT.replace(
            "fill",
            if attribute == "fill" {
                "x-fill"
            } else {
                "fill"
            },
        );
        format!("{rect} {attribute}=\"url(#e{link})\"/>")
    };
    let mut body = String::new();
    for link in 0..links {
        let inside = match link {
            0 => format!("{RECT}/>"),
            _ => used(link - 1),
        };
        body += &format!("<{kind} id=\"e{link}\" {open}>{inside}</{kind}>");
    }
    body + &used(links - 1)
}

#[test]
fn the_longest_chain_of_clips_accepted_is_drawn_on_a_small_stack() {
    let (links, plain) = deepest(|links| chain("clipPath", links));
    assert!(links >= 100, "{links}");
    assert!(drawn("clips", &plain));
}

#[test]
fn the_longest_chain_of_patterns_accepted_is_drawn_on_a_small_stack() {
    let (links, plain) = deepest(|links| chain("pattern", links));
    assert!(links >= 60, "{links}");
    assert!(drawn("patterns", &plain));
}

/// The primitives that take the most stack, each on the one before, and every other one
/// in the other color space, which adds a conversion at each link.
#[test]
fn the_longest_chain_of_primitives_accepted_is_drawn_on_a_small_stack() {
    let light = "<feDistantLight azimuth=\"1\" elevation=\"45\"/></feDiffuseLighting>";
    for (name, open, close) in [
        ("lights", "<feDiffuseLighting", light),
        (
            "blurs",
            "<feGaussianBlur stdDeviation=\"0.1\"",
            "</feGaussianBlur>",
        ),
    ] {
        let (links, plain) = deepest(|links| {
            let spaces = ["linearRGB", "sRGB"].iter().cycle().take(links);
            let primitives: String = spaces
                .map(|space| format!("{open} color-interpolation-filters=\"{space}\">{close}"))
                .collect();
            let square = format!("{RECT} filter=\"url(#f)\"/>");
            format!("<filter id=\"f\">{primitives}</filter>{square}")
        });
        assert_eq!(links, 127, "{name}");
        assert!(drawn(name, &plain), "{name}");
    }
}

/// `usvg` takes twice as long for each mask inside another, so no such chain reaches the
/// limit through the helper: this is one as long as the limit, written as it writes them.
#[test]
fn a_chain_of_masks_as_long_as_the_limit_is_drawn_on_a_small_stack() {
    let masked = |link: usize| format!("<g mask=\"url(#e{link})\">{RECT}/></g>");
    let mut defs = String::new();
    for link in 0..128 {
        let inside = match link {
            0 => format!("{RECT}/>"),
            _ => masked(link - 1),
        };
        defs += &format!(
            "<mask id=\"e{link}\" maskUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" width=\"20\" \
             height=\"20\">{inside}</mask>"
        );
    }
    let plain = Plain {
        document: document(&format!("<defs>{defs}</defs>{}", masked(127))),
        canvas: (20.0, 20.0),
        size: (20, 20),
    };
    assert!(drawn("masks", &plain));
}
