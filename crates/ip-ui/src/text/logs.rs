//! The log viewer (`LogsPage.xaml`).

pub(crate) const HEADING: &str = "Logs";
pub(crate) const LOG: &str = "Log";
pub(crate) const REFRESH: &str = "Refresh";
pub(crate) const COPY: &str = "Copy to Clipboard";
pub(crate) const OPEN_FOLDER: &str = "Open Folder";
pub(crate) const NO_LOG: &str = "No log file found.";
pub(crate) const CUT: &str = "Only the end of this log is shown: \"Copy to Clipboard\" \
     copies the whole run, \"Open Folder\" has the file.";

pub(crate) fn failed(reason: &str) -> String {
    format!("Failed to read log file: {reason}")
}
