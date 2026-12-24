//! The updates page (`UpdatesPage.xaml`) and its notice (`UpdateChecker.cs:102-122`).

pub(crate) const HEADING: &str = "Updates";
pub(crate) const CHECK: &str = "Check for updates";
pub(crate) const CHECKING: &str = "Checking for updates...";
pub(crate) const VIEW: &str = "View release";
pub(crate) const NONE: &str = "There are no updates available. You are using the latest version.";
pub(crate) const WHATS_NEW: &str = "What's New";
pub(crate) const DETAILS: &str = "Details";
pub(crate) const AVAILABLE_TITLE: &str = "InfoPanel Update Available";

pub(crate) fn using(version: &str) -> String {
    format!("You are using InfoPanel v{version}")
}

pub(crate) fn available(version: &str) -> String {
    format!("Version {version} is available.")
}

pub(crate) fn ready(version: &str) -> String {
    format!("Version {version} is ready to download.")
}

pub(crate) fn failed(reason: &str) -> String {
    format!("Could not check for updates: {reason}")
}

/// The title of a release, as the original shows its version.
pub(crate) fn title(version: &str) -> String {
    format!("v{version}")
}
