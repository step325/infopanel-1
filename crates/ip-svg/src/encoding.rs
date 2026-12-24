//! The text of a file. The names of Latin-1 and ASCII are read as .NET reads them without
//! add-ons (observed with `Svg.Skia`), where windows-1252 and the like are refused. Every
//! other file is taken for UTF-8 if it is valid as such: so one of 8 bits that declares
//! `utf-16`, which the original does not load, is shown here (observed).

use std::borrow::Cow;

/// The value of `encoding` in the XML declaration.
fn declared(bytes: &[u8]) -> Option<String> {
    let declaration = bytes.strip_prefix(b"<?xml")?;
    let end = declaration.windows(2).position(|pair| pair == b"?>")?;
    let declaration = std::str::from_utf8(&declaration[..end]).ok()?;
    let after = declaration.split_once("encoding")?.1.trim_start();
    let after = after.strip_prefix('=')?.trim_start();
    let quote = after.chars().next().filter(|&c| c == '"' || c == '\'')?;
    let name = after[1..].split_once(quote)?.0;
    Some(name.to_ascii_lowercase())
}

/// The file as UTF-8, without the mark at its start.
pub(crate) fn text(bytes: &[u8]) -> Result<Cow<'_, str>, String> {
    match declared(bytes).as_deref() {
        // Not the windows-1252 the web takes these names for.
        Some("iso-8859-1" | "iso_8859-1" | "latin1" | "l1") => {
            Ok(bytes.iter().copied().map(char::from).collect())
        }
        Some("us-ascii" | "ascii") => {
            let ascii = |&b: &u8| if b.is_ascii() { char::from(b) } else { '?' };
            Ok(bytes.iter().map(ascii).collect())
        }
        _ => {
            let text = std::str::from_utf8(bytes).map_err(|_| "the SVG is not UTF-8")?;
            Ok(Cow::Borrowed(text.trim_start_matches('\u{feff}')))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::text;

    fn read(declaration: &str) -> Option<String> {
        let mut bytes = declaration.as_bytes().to_vec();
        bytes.push(0xE9);
        text(&bytes)
            .ok()
            .map(|text| text.chars().skip(declaration.len()).collect())
    }

    #[test]
    fn the_names_of_latin_1_and_ascii_are_those_of_dotnet_observed() {
        for name in ["ISO-8859-1", "iso-8859-1", "latin1", "ISO_8859-1", "l1"] {
            let declaration = format!("<?xml version='1.0' encoding='{name}'?>");
            assert_eq!(read(&declaration).as_deref(), Some("\u{e9}"), "{name}");
        }
        for name in ["US-ASCII", "ascii"] {
            let declaration = format!("<?xml version=\"1.0\" encoding=\"{name}\"?>");
            assert_eq!(read(&declaration).as_deref(), Some("?"), "{name}");
        }
        for name in ["UTF-8", "windows-1252", "ISO-8859-15"] {
            let declaration = format!("<?xml version=\"1.0\" encoding=\"{name}\"?>");
            assert_eq!(read(&declaration), None, "{name}");
        }
        assert_eq!(read(""), None);
    }
}
