//! What of the settings of the C# program does not come with the first copy: its start
//! with Windows, which is a task of its own and not one of this program.

use std::io::{self, Read, Write};
use std::path::Path;

use crate::atomic::copy_new_with;

const OPEN: &[u8] = b"<AutoStart>";
const CLOSE: &[u8] = b"</AutoStart>";

/// Whether this entry at the root is the settings or their backup.
pub(crate) fn is_settings(name: &str) -> bool {
    ["settings.xml", "settings.xml.bak"]
        .iter()
        .any(|wanted| name.eq_ignore_ascii_case(wanted))
}

fn find(bytes: &[u8], wanted: &[u8]) -> Option<usize> {
    bytes.windows(wanted.len()).position(|part| part == wanted)
}

/// `bytes` with every `AutoStart` element saying `false`; the rest is kept byte for byte,
/// also of a file that cannot be read as settings.
fn without_autostart(mut bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + 1);
    while let Some(at) = find(bytes, OPEN) {
        let (before, value) = bytes.split_at(at + OPEN.len());
        out.extend_from_slice(before);
        let Some(end) = find(value, CLOSE) else {
            bytes = value;
            break;
        };
        out.extend_from_slice(b"false");
        bytes = &value[end..];
    }
    out.extend_from_slice(bytes);
    out
}

/// Copies a settings file into a file that is not there yet, with the start with Windows
/// off.
pub(crate) fn copy_settings(source: &Path, target: &Path) -> io::Result<()> {
    copy_new_with(source, target, |from, to| {
        let mut bytes = Vec::new();
        from.read_to_end(&mut bytes)?;
        to.write_all(&without_autostart(&bytes))
    })
}

#[cfg(test)]
mod tests {
    use super::without_autostart;

    #[test]
    fn a_file_cut_short_keeps_what_it_has() {
        let cut = b"<a><AutoStart>tr";
        assert_eq!(without_autostart(cut), cut);
        let twice = b"<AutoStart>true</AutoStart><AutoStart>True</AutoStart>";
        let off = b"<AutoStart>false</AutoStart><AutoStart>false</AutoStart>";
        assert_eq!(without_autostart(twice), off);
    }
}
