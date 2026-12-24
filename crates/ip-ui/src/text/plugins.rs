//! The plugins page (`PluginsPage.xaml`, `PluginProperties.xaml`).

use ip_plugins::Category;

pub(crate) const HEADING: &str = "Plugin Framework";
pub(crate) const WARNING: &str = "Warning! Plugins run under the same privileges as InfoPanel \
     (Administrator). Do not load untrusted plugins. Always verify the source of the plugin. \
     If unsure, do NOT install the plugin.";
pub(crate) const DEVELOP: &str = "If you would like to develop a plugin, visit our GitHub and \
     reference Infopanel.Extras project for guidelines.";
pub(crate) const IMPORT: &str = "Import Plugin";
pub(crate) const OPEN_FOLDER: &str = "Open Plugins Folder";
pub(crate) const BUNDLED: &str = "Bundled Plugins";
pub(crate) const USER: &str = "User Plugins";
pub(crate) const INSTALLED_TAB: &str = "Installed";
pub(crate) const DISCOVER_TAB: &str = "Discover";
pub(crate) const ENABLED: &str = "Enabled";
pub(crate) const REMOVE: &str = "Uninstall plugin";
pub(crate) const NOT_LOADED: &str = "Plugin not loaded.";
pub(crate) const STARTING: &str = "Starting...";
pub(crate) const STARTING_SLOWLY: &str = "Still starting...";
pub(crate) const OPEN_CONFIG: &str = "Open Config File";
pub(crate) const RELOAD: &str = "Reload";

pub(crate) const UNINSTALL_TITLE: &str = "Uninstall Plugin";
pub(crate) const UNINSTALL: &str = "Uninstall";
pub(crate) const REPLACE_TITLE: &str = "Replace a plugin";
pub(crate) const REPLACE: &str = "Replace";

pub(crate) const SEARCH: &str = "Search plugins";
pub(crate) const CATEGORY: &str = "Category";
pub(crate) const ALL: &str = "All";
pub(crate) const LOADING: &str = "Loading plugins...";
pub(crate) const LOADING_RELEASES: &str = "Loading releases...";
pub(crate) const RETRY: &str = "Retry";
pub(crate) const SHOW_RELEASES: &str = "Show releases";
pub(crate) const INSTALL: &str = "Install";
pub(crate) const UPDATE: &str = "Update";
pub(crate) const INSTALLING: &str = "Installing...";
pub(crate) const NO_DOWNLOAD: &str = "No release to install.";
pub(crate) const WHATS_NEW: &str = "What's New";
pub(crate) const PREVIOUS: &str = "Previous Releases";
pub(crate) const GITHUB: &str = "GitHub";
pub(crate) const INSTALLED: &str = "Installed";

pub(crate) const CATEGORIES: [Category; 4] = [
    Category::Media,
    Category::Monitoring,
    Category::Utilities,
    Category::Other,
];

pub(crate) fn category(category: Category) -> &'static str {
    match category {
        Category::Media => "Media",
        Category::Monitoring => "Monitoring",
        Category::Utilities => "Utilities",
        Category::Other => "Other",
    }
}

pub(crate) fn made_by(version: Option<&str>, author: Option<&str>) -> String {
    let version = version.map(|version| format!("v{version}"));
    let author = author.map(|author| format!("by {author}"));
    let parts: Vec<_> = [version, author].into_iter().flatten().collect();
    parts.join(" ")
}

pub(crate) fn cpu(percent: &str) -> String {
    format!("CPU {percent}%")
}

pub(crate) fn memory(shown: &str) -> String {
    format!("MEM {shown}")
}

/// The line under the name of a plugin of the catalogue.
pub(crate) fn author(author: &str, category: &str) -> String {
    format!("by {author} \u{b7} {category}")
}

pub(crate) fn uninstall_message(name: &str) -> String {
    format!(
        "Are you sure you want to uninstall \"{name}\"? This will delete the plugin folder \
         from disk."
    )
}

pub(crate) fn replace_message(folder: &str, hub: Option<&str>) -> String {
    let marked = hub.map_or_else(String::new, |hub| format!(" It is marked as {hub}."));
    format!("The archive would replace another plugin, {folder}.{marked}")
}

pub(crate) fn failed(reason: &str) -> String {
    format!("Failed: {reason}")
}

pub(crate) fn restarting(reason: &str) -> String {
    format!("Restarting: {reason}")
}

pub(crate) fn installed_version(version: Option<&str>) -> String {
    match version {
        Some(version) => format!("{INSTALLED} {version}"),
        None => INSTALLED.to_owned(),
    }
}

pub(crate) fn update_available(installed: &str, latest: &str) -> String {
    format!("Update available: {installed} -> {latest}")
}

pub(crate) fn latest(version: &str) -> String {
    format!("Latest version {version}")
}

/// A release in the list of the others: a test release is said to be one.
pub(crate) fn release_name(version: &str, test: bool) -> String {
    if test {
        format!("{version} (pre-release)")
    } else {
        version.to_owned()
    }
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The day of a moment as GitHub writes it, `2026-12-05T23:30:00Z`, as `Dec 5, 2026`.
/// The day is that of the text, in UTC: the interface has no time zone of its own.
fn day(moment: &str) -> Option<String> {
    let mut parts = moment.get(..10)?.split('-');
    let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
    let month = MONTHS.get(month.parse::<usize>().ok()?.checked_sub(1)?)?;
    let (year, day) = (year.parse::<u16>().ok()?, day.parse::<u8>().ok()?);
    Some(format!("{month} {day}, {year}"))
}

/// `what` of a release, with when it was published; as written if that is no date.
pub(crate) fn dated(what: &str, published_at: &str) -> String {
    if published_at.is_empty() {
        return what.to_owned();
    }
    let when = day(published_at).unwrap_or_else(|| published_at.to_owned());
    format!("{what}, {when}")
}
