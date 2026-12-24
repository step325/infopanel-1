//! The expected values are observed with `tools/oracle/ui-pages`.

use super::{Line, Span, lines, split_summary};

/// `B"text"` for bold, `R"text"` for the rest, as the oracle prints them.
fn written(markdown: &str) -> Vec<String> {
    let span = |span: &Span| {
        let kind = if span.bold { 'B' } else { 'R' };
        format!("{kind}\"{}\"", span.text)
    };
    lines(markdown)
        .iter()
        .map(|line| match line {
            Line::Heading(text) => format!("H\"{text}\""),
            Line::Text(spans) => spans.iter().map(span).collect::<Vec<_>>().join(" "),
        })
        .collect()
}

#[test]
fn headings_points_and_bold_are_those_of_the_original() {
    let text = "# Title\n## Added\n- a **bold** one\n* two\n\nplain\n## Fixed\n-not a bullet";
    let shown = [
        "H\"Added\"",
        "R\"  \u{2022} a \" B\"bold\" R\" one\"",
        "R\"  \u{2022} two\"",
        "R\"plain\"",
        "H\"Fixed\"",
        "R\"-not a bullet\"",
    ];
    assert_eq!(written(text), shown);
    let text = "  - **all**  \n**x** and **y**!\n****\n**open";
    let shown = [
        "R\"  \u{2022} \" B\"all\"",
        "B\"x\" R\" and \" B\"y\" R\"!\"",
        "R\"****\"",
        "R\"**open\"",
    ];
    assert_eq!(written(text), shown);
    assert_eq!(written("   "), [""; 0]);
    let text = "#NoSpace\n### Third\n- ";
    assert_eq!(written(text), ["R\"#NoSpace\"", "R\"### Third\"", "R\"-\""]);
    assert_eq!(written("a\r\n# skipped\r\nb"), ["R\"a\"", "R\"b\""]);
    assert_eq!(written("é**é**é"), ["R\"é\" B\"é\" R\"é\""]);
}

#[test]
fn the_summary_is_split_as_the_original_splits_it() {
    let split = |text| split_summary(text);
    let found = |summary: &str, details: &str| (Some(summary.to_owned()), details.to_owned());
    let whole = |text: &str| (None, text.to_owned());
    let first = "## Summary\nShort.\n---\n## Added\n- one";
    assert_eq!(split(first), found("Short.", "## Added\n- one"));
    assert_eq!(
        split("## Summary\r\nA\r\nB\r\n---\r\nrest"),
        found("A\nB", "rest")
    );
    assert_eq!(
        split("intro\n## Summary\n  s  \n---\n  d  "),
        found("s", "d")
    );
    for text in [
        "no header at all",
        "## Summary\n---\nrest",
        "## Summary\nonly",
        "## Summary\ns\n----\nd",
        "## Summary\ns\n---",
    ] {
        assert_eq!(split(text), whole(text), "{text}");
    }
}
