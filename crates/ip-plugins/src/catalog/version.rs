//! Versions as `System.Version` reads them: two to four numbers, not semantic versioning.

/// A version; the numbers that are not written count as zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DotNetVersion([i32; 4]);

impl DotNetVersion {
    /// Reads what `Version.TryParse` reads (observed with `tools/oracle/plugin-files`):
    /// each number may have spaces around it and a `+`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut numbers = [0; 4];
        let mut count = 0;
        for part in text.split('.') {
            let part = part.trim();
            let digits = part.strip_prefix('+').unwrap_or(part);
            if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            *numbers.get_mut(count)? = digits.parse().ok()?;
            count += 1;
        }
        (count >= 2).then_some(Self(numbers))
    }
}

/// A tag without the `v` GitHub tags carry.
pub(super) fn without_v(version: &str) -> &str {
    let version = version.trim();
    version.strip_prefix(['v', 'V']).unwrap_or(version)
}

/// Whether `latest` is newer than `installed`; `false` when either cannot be read.
///
/// Unlike the original a leading `v` does not hide an update, and `1.0.0` is not newer
/// than `1.0`: the original would offer it again after every install.
pub fn is_update(latest: &str, installed: &str) -> bool {
    let read = |text| DotNetVersion::parse(without_v(text));
    matches!((read(latest), read(installed)), (Some(a), Some(b)) if a > b)
}
