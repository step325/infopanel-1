use super::{XmlContent, XmlElement};

/// Writes an element as `XmlWriter` does with `Indent = true`: two spaces per level, and
/// `newline` both between elements and in place of every line end of a text.
pub(crate) fn emit(element: &XmlElement, newline: &str, out: &mut String) {
    write_element(element, 0, newline, out);
}

fn write_element(element: &XmlElement, depth: usize, newline: &str, out: &mut String) {
    out.push('<');
    out.push_str(&element.name);
    for (name, value) in &element.attributes {
        out.push(' ');
        out.push_str(name);
        out.push_str("=\"");
        write_attribute(value, out);
        out.push('"');
    }
    match &element.content {
        XmlContent::Empty => return out.push_str(" />"),
        XmlContent::Elements(children) if children.is_empty() => return out.push_str(" />"),
        XmlContent::Elements(children) => {
            out.push('>');
            for child in children {
                break_line(depth + 1, newline, out);
                write_element(child, depth + 1, newline, out);
            }
            break_line(depth, newline, out);
        }
        XmlContent::Text(text) => {
            out.push('>');
            write_text(text, newline, out);
        }
    }
    out.push_str("</");
    out.push_str(&element.name);
    out.push('>');
}

fn break_line(depth: usize, newline: &str, out: &mut String) {
    out.push_str(newline);
    for _ in 0..depth {
        out.push_str("  ");
    }
}

/// The characters XML 1.0 has; .NET throws on the others, which are dropped here.
fn is_allowed(character: char) -> bool {
    matches!(character, '\t' | '\n' | '\r' | ' '..='\u{fffd}' | '\u{10000}'..)
}

fn write_text(text: &str, newline: &str, out: &mut String) {
    let mut characters = text.chars().filter(|&c| is_allowed(c)).peekable();
    while let Some(character) = characters.next() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' if characters.peek() == Some(&'\n') => {}
            '\r' | '\n' => out.push_str(newline),
            other => out.push(other),
        }
    }
}

fn write_attribute(value: &str, out: &mut String) {
    for character in value.chars().filter(|&c| is_allowed(c)) {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#x9;"),
            '\n' => out.push_str("&#xA;"),
            '\r' => out.push_str("&#xD;"),
            other => out.push(other),
        }
    }
}
