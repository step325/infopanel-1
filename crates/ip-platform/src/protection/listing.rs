//! What a folder holds, as the system tells it entry by entry.

use std::io;
use std::path::PathBuf;

use super::MAX_ENTRIES;

/// The paths of `entries`, up to one more than [`MAX_ENTRIES`], which is enough to tell
/// that there are too many. `None` if one of them cannot be read: it is not to be skipped.
pub(super) fn gathered(entries: impl Iterator<Item = io::Result<PathBuf>>) -> Option<Vec<PathBuf>> {
    entries.take(MAX_ENTRIES + 1).map(Result::ok).collect()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::io;
    use std::path::PathBuf;

    use super::{MAX_ENTRIES, gathered};

    fn named(number: usize) -> io::Result<PathBuf> {
        Ok(PathBuf::from(number.to_string()))
    }

    #[test]
    fn an_entry_that_cannot_be_read_fails_the_whole_listing() {
        let entries = [named(1), Err(io::Error::other("no")), named(2)];
        assert_eq!(gathered(entries.into_iter()), None);
        let all = gathered([named(1), named(2)].into_iter()).unwrap();
        assert_eq!(all, [PathBuf::from("1"), PathBuf::from("2")]);
        assert_eq!(gathered([].into_iter()), Some(Vec::new()));
    }

    /// One more than the limit is what tells the walk that there are too many.
    #[test]
    fn one_entry_more_than_the_limit_is_given_and_no_more() {
        let listed = gathered((0..MAX_ENTRIES + 5).map(named)).unwrap();
        assert_eq!(listed.len(), MAX_ENTRIES + 1);
    }
}
