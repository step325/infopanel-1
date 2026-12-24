//! Where every case of `cases.tsv` puts its glyphs, against what RichTextKit 0.4.167 does
//! in the oracle: everything here is observed, nothing is deduced.

#![allow(clippy::unwrap_used, clippy::panic)]

mod common;

use common::{assert_fonts, number, rows};
use ip_render::{FontChoice, FontLibrary, TextLayout, TextRequest};

/// The oracle prints four decimals, and both sides add the same `f32` in the same order.
const TOLERANCE: f32 = 0.002;

fn close(actual: f32, expected: &str, what: &str, case: &str) {
    let expected: f32 = number(expected);
    assert!(
        (actual - expected).abs() <= TOLERANCE,
        "{case}: {what} is {actual}, the oracle says {expected}"
    );
}

fn request(row: &[String]) -> (TextRequest<'_>, f32, String) {
    let flags = row[5].as_str();
    let has = |flag| flags.contains(flag);
    let style = if row[2] == "-" { "" } else { &row[2] };
    let request = TextRequest {
        font: FontChoice {
            family: &row[1],
            style,
            bold: has('b'),
            italic: has('i'),
        },
        size: number(&row[3]),
        underline: has('u'),
        strikeout: has('s'),
        wrap: has('w'),
        ellipsis: has('e'),
        width: number(&row[6]),
        right_align: has('r'),
        center_align: has('c'),
    };
    let text = row.get(7).map_or("", String::as_str);
    let text = text.replace("\\n", "\n").replace("\\r", "\r");
    (request, number(&row[4]), text)
}

fn compare_lines(layout: &TextLayout, expected: &[Vec<String>], case: &str) {
    let mut lines = layout.lines.iter();
    let mut runs = [].iter();
    for row in expected {
        if row[0] == "line" {
            assert!(runs.next().is_none(), "{case}: too many runs");
            let line = lines
                .next()
                .unwrap_or_else(|| panic!("{case}: line missing"));
            close(line.y, &row[1], "line y", case);
            close(line.height, &row[2], "line height", case);
            close(line.baseline, &row[3], "baseline", case);
            close(line.width, &row[4], "line width", case);
            runs = line.runs.iter();
            continue;
        }
        let run = runs.next().unwrap_or_else(|| panic!("{case}: run missing"));
        assert_eq!(format!("{:?}", run.kind), row[1], "{case}: run kind");
        assert_eq!(run.family, row[2], "{case}: family of the run");
        assert_eq!(
            (run.start, run.len),
            (number(&row[3]), number(&row[4])),
            "{case}: run span"
        );
        close(run.x, &row[5], "run x", case);
        close(run.width, &row[6], "run width", case);
        let glyphs: Vec<String> = run.glyphs.iter().map(u16::to_string).collect();
        assert_eq!(glyphs.join(","), row[7], "{case}: glyphs");
        for (position, pair) in run.positions.iter().zip(row[8].split(',')) {
            let (x, y) = pair.split_once(':').unwrap();
            close(position.0, x, "glyph x", case);
            close(position.1, y, "glyph y", case);
        }
    }
    assert!(lines.next().is_none(), "{case}: too many lines");
    assert!(runs.next().is_none(), "{case}: too many runs");
}

#[test]
fn every_case_is_laid_out_as_richtextkit_does_observed() {
    let mut fonts = FontLibrary::new();
    assert_fonts(&mut fonts);
    let cases = rows("cases.tsv");
    let dump = rows("layout.tsv");
    let mut blocks = dump.chunk_by(|_, next| next[0] != "case");
    for row in &cases {
        let id = row[0].as_str();
        let block = blocks.next().unwrap();
        let head = &block[0];
        assert_eq!(head[1], id);
        let (request, font_scale, text) = request(row);
        let face = fonts.face_info(&request.font).unwrap();
        let chosen = (face.family.as_str(), face.weight, face.width, face.slant);
        let expected = (
            head[2].as_str(),
            number(&head[3]),
            number(&head[4]),
            number(&head[5]),
        );
        assert_eq!(chosen, expected, "{id}: typeface");
        let (width, height) = fonts.measure(&text, &request, font_scale).unwrap();
        close(width, &head[6], "MeasureString width", id);
        close(height, &head[7], "MeasureString height", id);
        let layout = fonts.layout(&text, &request, font_scale).unwrap();
        close(layout.measured_width, &head[8], "MeasuredWidth", id);
        close(layout.offset_x, &head[9], "shift to the left of X", id);
        compare_lines(&layout, &block[1..], id);
    }
    assert_eq!(cases.len(), 191);
}
