//! What the diagnostic sample tests share.

use std::path::PathBuf;

/// A file in the temporary directory, removed at the end of the test.
pub struct Temp(pub PathBuf);

impl Temp {
    pub fn new(name: &str) -> Self {
        let file = format!("ip-sensors-{}-{name}.bin", std::process::id());
        Self(std::env::temp_dir().join(file))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The bytes of `needle` occur somewhere in `bytes`.
pub fn holds(bytes: &[u8], needle: impl AsRef<[u8]>) -> bool {
    let needle = needle.as_ref();
    bytes.windows(needle.len()).any(|w| w == needle)
}
