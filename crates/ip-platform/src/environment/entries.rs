//! The block of the environment as Windows gives it.

/// The names and values of a block of `name=value` strings, each ended by a NUL, the
/// last followed by an empty one. A `=` that starts an entry is part of its name, as in
/// the `=C:` of the current folder of a drive.
pub(super) fn split(block: &[u16]) -> impl Iterator<Item = (&[u16], &[u16])> {
    let entries = block.split(|&unit| unit == 0);
    let entries = entries.take_while(|entry| !entry.is_empty());
    entries.map(|entry| {
        let equals = |&unit: &u16| unit == u16::from(b'=');
        match entry.iter().skip(1).position(equals) {
            Some(at) => (&entry[..=at], &entry[at + 2..]),
            None => (entry, &entry[entry.len()..]),
        }
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::split;

    fn read(block: &str) -> Vec<(String, String)> {
        let units: Vec<u16> = block.encode_utf16().collect();
        let text = |part| String::from_utf16(part).unwrap();
        split(&units).map(|(n, v)| (text(n), text(v))).collect()
    }

    fn pair(name: &str, value: &str) -> (String, String) {
        (name.to_owned(), value.to_owned())
    }

    #[test]
    fn a_name_ends_at_the_first_equals_after_its_first_character() {
        let found = read("=C:=C:\\a\0A=b=c\0E=\0alone\0=\0\0X=1\0");
        let wanted = [
            pair("=C:", "C:\\a"),
            pair("A", "b=c"),
            pair("E", ""),
            pair("alone", ""),
            pair("=", ""),
        ];
        assert_eq!(found, wanted);
        assert!(read("").is_empty());
        assert!(read("\0\0").is_empty());
        assert_eq!(read("A=1"), [pair("A", "1")]);
    }
}
