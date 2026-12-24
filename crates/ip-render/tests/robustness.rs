//! Texts the oracle does not cover must still be laid out: no hang and no panic.

#![allow(clippy::unwrap_used)]

mod common;

use common::choice;
use ip_render::{FontLibrary, TextRequest};

#[test]
fn odd_texts_in_narrow_boxes_end_in_a_layout() {
    let mut fonts = FontLibrary::new();
    let texts = [
        "שלום עולם וברכה",
        "GPU مرحبا 45 °C",
        "\n\n  \n",
        "   \t  x",
        "a\u{301}\u{301}\u{301} \u{200d}👨\u{200d}👩 ",
        "\u{2028}\u{2029}\u{85}\r\r\n",
        "\u{10ffff}\u{e000}\u{fffd}",
    ];
    for text in texts {
        for width in [0, 1, 7, 30] {
            for (wrap, ellipsis) in [(true, true), (false, true), (false, false)] {
                let request = TextRequest {
                    font: choice("Liberation Sans", "Regular"),
                    size: 20,
                    underline: true,
                    strikeout: true,
                    wrap,
                    ellipsis,
                    width,
                    right_align: true,
                    center_align: false,
                };
                let layout = fonts.layout(text, &request, 1.33).unwrap();
                assert!(layout.measured_height.is_finite(), "{text:?} {width}");
                assert!(layout.lines.len() <= text.chars().count() + 1, "{text:?}");
            }
        }
    }
}
