//! Whether the program runs as administrator, which the original requires
//! (`Resources/app.manifest:10`).

use crate::PlatformError;

#[cfg(windows)]
#[allow(unsafe_code)]
mod windows;

/// The identifier of the user of this process, as `S-1-...`.
#[cfg(windows)]
pub(crate) fn user_sid() -> Result<String, PlatformError> {
    windows::user_sid()
}

/// True when the process is elevated: on Linux, when it runs as root.
pub fn is_elevated() -> Result<bool, PlatformError> {
    #[cfg(windows)]
    {
        windows::is_elevated()
    }
    #[cfg(not(windows))]
    {
        let status = std::fs::read_to_string("/proc/self/status")
            .map_err(crate::error::system("read the privileges"))?;
        let user = effective_uid(&status);
        user.map(|user| user == 0)
            .ok_or(PlatformError::Unsupported("asking for the privileges"))
    }
}

/// The second number of the `Uid:` line of `/proc/self/status`.
#[cfg(not(windows))]
fn effective_uid(status: &str) -> Option<u32> {
    let line = status.lines().find_map(|line| line.strip_prefix("Uid:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::effective_uid;

    #[test]
    fn the_effective_user_is_the_second_number() {
        let status = "Name:\tx\nUid:\t1000\t0\t1000\t1000\nGid:\t5\t5\t5\t5\n";
        assert_eq!(effective_uid(status), Some(0));
        assert_eq!(effective_uid("Name:\tx\n"), None);
        assert_eq!(effective_uid("Uid:\t1000\n"), None);
    }
}
