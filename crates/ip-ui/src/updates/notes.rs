//! The mini formatting of release notes (`UpdatesPage.xaml.cs:110-243`).

use eframe::egui::{RichText, Ui};

/// A piece of a line, bold or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Span {
    pub text: String,
    pub bold: bool,
}

/// A line of notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Line {
    /// `## Added`.
    Heading(String),
    /// Text or a point of a list, the point already written.
    Text(Vec<Span>),
}

/// The pairs of `**`, as the lazy pattern `\*\*(.+?)\*\*` finds them.
fn spans(text: &str) -> Vec<Span> {
    let span = |text: &str, bold| Span {
        text: text.to_owned(),
        bold,
    };
    let mut found = Vec::new();
    let mut rest = text;
    let mut from = 0;
    while let Some(open) = rest[from..].find("**").map(|at| at + from) {
        let inside = open + 2;
        // At least one character between the two.
        let first = rest[inside..].chars().next().map_or(0, char::len_utf8);
        let close = rest
            .get(inside + first..)
            .and_then(|after| after.find("**"))
            .map(|at| at + inside + first);
        let Some(close) = close.filter(|_| first > 0) else {
            from = open + 1;
            if rest.get(from..).is_none() {
                break;
            }
            continue;
        };
        if open > 0 {
            found.push(span(&rest[..open], false));
        }
        found.push(span(&rest[inside..close], true));
        rest = &rest[close + 2..];
        from = 0;
    }
    if !rest.is_empty() {
        found.push(span(rest, false));
    }
    found
}

/// The lines of the notes: empty ones and top headings are left out.
pub(crate) fn lines(markdown: &str) -> Vec<Line> {
    let kept = markdown.split('\n').map(str::trim);
    let kept = kept.filter(|line| !line.is_empty() && !line.starts_with("# "));
    kept.map(|line| {
        if let Some(header) = line.strip_prefix("## ") {
            return Line::Heading(header.to_owned());
        }
        match line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            Some(point) => Line::Text(spans(&format!("  \u{2022} {point}"))),
            None => Line::Text(spans(line)),
        }
    })
    .collect()
}

/// The part between `## Summary` and a line `---`, and what follows it; all of it as
/// details when there is no such part.
pub(crate) fn split_summary(changelog: &str) -> (Option<String>, String) {
    let whole = || (None, changelog.to_owned());
    let normalized = changelog.replace("\r\n", "\n");
    let Some((_, after)) = normalized.split_once("## Summary") else {
        return whole();
    };
    let Some((summary, details)) = after.split_once("\n---\n") else {
        return whole();
    };
    match summary.trim() {
        "" => whole(),
        summary => (Some(summary.to_owned()), details.trim().to_owned()),
    }
}

fn text_line(ui: &mut Ui, spans: &[Span]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for span in spans {
            let text = RichText::new(&span.text);
            ui.label(if span.bold { text.strong() } else { text });
        }
    });
}

fn heading(ui: &mut Ui, apart: bool, text: &str) {
    if apart {
        ui.add_space(6.0);
    }
    ui.strong(text);
}

/// Draws the notes.
pub(crate) fn show(ui: &mut Ui, markdown: &str) {
    for (at, line) in lines(markdown).iter().enumerate() {
        match line {
            Line::Heading(text) => heading(ui, at > 0, text),
            Line::Text(spans) => text_line(ui, spans),
        }
    }
}

#[cfg(test)]
mod tests;
