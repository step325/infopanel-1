//! `plugins.bin`, which despite its name is text: the DLL paths of the plugins the user
//! turned off, one per line (`PluginMonitor.cs:48-80`, `File.WriteAllLines`).

use std::ffi::OsString;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

/// The plugins that are off, in the order of the file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisabledPlugins {
    keys: Vec<String>,
}

impl DisabledPlugins {
    /// Reads the bytes of a file, splitting lines as `File.ReadAllLines` does: CR, LF or
    /// both, with or without a byte order mark.
    pub fn parse(bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let mut rest = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let mut keys = Vec::new();
        while !rest.is_empty() {
            let end = rest.find(['\r', '\n']).unwrap_or(rest.len());
            let (line, ending) = rest.split_at(end);
            keys.push(line.to_owned());
            let skip = if ending.starts_with("\r\n") { 2 } else { 1 };
            rest = ending.get(skip..).unwrap_or_default();
        }
        Self { keys }
    }

    /// The bytes the original writes on Windows: every line ended by CR LF, no mark.
    pub fn to_bytes(&self) -> Vec<u8> {
        let lines = self.keys.iter().map(|key| format!("{key}\r\n"));
        lines.collect::<String>().into_bytes()
    }

    /// Reads the file; one that is not there turns nothing off. Any other failure is an
    /// error, so that a list that was not read is not saved over.
    pub fn load(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => Ok(Self::parse(&bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    /// Writes the file through a temporary one beside it, creating the folder.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut temporary = OsString::from(path);
        temporary.push(".tmp");
        let temporary = PathBuf::from(temporary);
        fs::write(&temporary, self.to_bytes())?;
        fs::rename(temporary, path)
    }

    /// Whether the plugin saved as `key` is on. The comparison is exact, case included.
    pub fn is_enabled(&self, key: &str) -> bool {
        self.keys.iter().all(|off| off != key)
    }

    /// Turns a plugin on or off. Only the user's choice belongs here: the original saves
    /// every plugin that is not running, and loses the ones that crashed.
    pub fn set_enabled(&mut self, key: &str, enabled: bool) {
        if enabled {
            self.keys.retain(|off| off != key);
        } else if self.is_enabled(key) {
            self.keys.push(key.to_owned());
        }
    }

    /// The lines of the file.
    pub fn keys(&self) -> &[String] {
        &self.keys
    }
}
