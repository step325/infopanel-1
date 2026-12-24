//! Small files that unfold into a lot: pictures, nesting, repetition.

use std::io::Write;

use super::{Case, RECT, WHOLE, file};
use crate::common::base64;

/// A black PNG of one bit a pixel, written a row at a time: a few KB of it for each
/// hundred MB of picture.
fn png(side: u32) -> String {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, side, side);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::One);
    let mut writer = encoder.write_header().unwrap();
    let mut stream = writer.stream_writer().unwrap();
    let row = vec![0; side.div_ceil(8) as usize];
    for _ in 0..side {
        stream.write_all(&row).unwrap();
    }
    stream.finish().unwrap();
    drop(writer);
    format!(
        "<image width=\"1000\" height=\"1000\" xlink:href=\"data:image/png;base64,{}\"/>",
        base64(&bytes)
    )
}

fn masked_picture() -> Case {
    let used = RECT.replace("/>", " mask=\"url(#m)\"/>").repeat(50);
    let body = format!(
        "<mask id=\"m\" maskUnits=\"userSpaceOnUse\" {WHOLE}>{}</mask>{used}",
        png(8000)
    );
    file("pngmask", &body)
}

fn gradient() -> Case {
    let stops: String = (0..50_000)
        .map(|i| {
            let offset = f64::from(i) / 50_000.0;
            let color = i * 300 % 0x00ff_ffff;
            format!("<stop offset=\"{offset}\" stop-color=\"#{color:06x}\"/>")
        })
        .collect();
    let used = RECT.replace("#fff", "url(#g)").repeat(2000);
    let body = format!(
        "<linearGradient id=\"g\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"0\" x2=\"1000\" \
         y2=\"0\">{stops}</linearGradient>{used}"
    );
    file("grad", &body)
}

/// `depth` groups around two squares.
fn nested(name: &str, open: &str, depth: usize) -> Case {
    let body = open.repeat(depth) + RECT + RECT + &"</g>".repeat(depth);
    file(name, &body)
}

/// Few references that make far more elements than the file holds.
fn uses() -> Case {
    let many = "<rect width=\"1\" height=\"1\"/>".repeat(400);
    let uses = "<use xlink:href=\"#a\"/>".repeat(10_000);
    file(
        "uses",
        &format!("<defs><g id=\"a\">{many}</g></defs>{uses}"),
    )
}

pub fn cases() -> Vec<Case> {
    let group = format!("<g opacity=\"0.99\">{}</g>", RECT.repeat(2)).repeat(5000);
    let big = "<g opacity=\".9\"><path d=\"M0 0L9 9L0 9Z\"/><path d=\"M1 0L9 9L0 9Z\"/></g>";
    let letters = "W@".repeat(60_000);
    let offsets = "<feOffset dx=\"1\"/>".repeat(20_000);
    let square = RECT.replace("/>", " filter=\"url(#f)\"/>");
    vec![
        file("png30000", &png(30_000)),
        masked_picture(),
        gradient(),
        file("groups5000", &group),
        file("bigdoc", &big.repeat(70_000)),
        nested("nest250", "<g opacity=\".9\">", 250),
        nested("nest1000", "<g opacity=\"0.999\">", 1000),
        nested("nest100000", "<g opacity=\"0.999\">", 100_000),
        uses(),
        file(
            "offsets",
            &format!("<filter id=\"f\">{offsets}</filter>{square}"),
        ),
        file(
            "text",
            &format!("<text y=\"100\" font-size=\"20\" fill=\"#fff\">{letters}</text>"),
        ),
    ]
}
