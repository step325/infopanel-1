//! `PluginInfo.ini`, read as `ini-parser` 2.5.3 reads it (observed with
//! `tools/oracle/plugin-files`): names are case sensitive, `;` starts a comment only at
//! the start of a line, quotes are part of the value. Where the original throws, and takes
//! every plugin with it, the bad line is skipped and the first value wins.

/// What a plugin says about itself. Every field is optional.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginInfo {
    /// Name shown for the package.
    pub name: Option<String>,
    /// What it does.
    pub description: Option<String>,
    /// Who wrote it.
    pub author: Option<String>,
    /// Its version, as written.
    pub version: Option<String>,
    /// Its web page.
    pub website: Option<String>,
}

impl PluginInfo {
    /// Reads the section `[PluginInfo]` of the file, as UTF-8 with or without a byte order
    /// mark. The original reads a file without the mark as ASCII and loses the accents.
    pub fn parse(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let mut info = Self::default();
        let mut inside = false;
        for line in text.lines().map(str::trim) {
            if let Some(header) = line.strip_prefix('[') {
                let section = header.split_once(']').map(|(name, _)| name.trim());
                inside = section == Some("PluginInfo");
            } else if inside && !line.starts_with(';') {
                info.read(line);
            }
        }
        info
    }

    fn read(&mut self, line: &str) {
        let Some((key, value)) = line.split_once('=') else {
            return;
        };
        let field = match key.trim() {
            "Name" => &mut self.name,
            "Description" => &mut self.description,
            "Author" => &mut self.author,
            "Version" => &mut self.version,
            "Website" => &mut self.website,
            _ => return,
        };
        field.get_or_insert_with(|| value.trim().to_owned());
    }
}
