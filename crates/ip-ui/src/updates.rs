//! The logic of the updates page, without the window.

pub(crate) mod notes;

use ip_plugins::DotNetVersion;

/// The releases of the fork: nothing is downloaded or started by the program.
pub const RELEASES_URL: &str = "https://github.com/step325/infopanel-1/releases";

/// `IsNewerVersion` (`UpdateChecker.cs:136-155`): the numbers first, then a final one
/// over a preview of the same numbers. A version that cannot be read is never newer.
/// Unlike the original `1.0.0` is not newer than `1.0` (see `ip_plugins::is_update`).
pub(crate) fn is_newer(latest: &str, current: &str) -> bool {
    let split = |version: &str| {
        let version = version.trim_start_matches('v');
        let (numbers, preview) = match version.split_once('-') {
            Some((numbers, preview)) => (numbers, Some(preview.to_owned())),
            None => (version, None),
        };
        DotNetVersion::parse(numbers).map(|numbers| (numbers, preview.is_some()))
    };
    let (Some(latest), Some(current)) = (split(latest), split(current)) else {
        return false;
    };
    latest.0 > current.0 || (latest.0 == current.0 && current.1 && !latest.1)
}
