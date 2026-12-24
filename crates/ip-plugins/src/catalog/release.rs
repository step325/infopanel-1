//! The releases of a repository, as `GET /repos/{owner}/{name}/releases` of GitHub lists
//! them, newest first.

use serde::Deserialize;

use super::CatalogError;
use super::version::without_v;

/// The archive of a release.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Asset {
    /// Its file name.
    pub name: String,
    /// Where to download it.
    #[serde(rename = "browser_download_url")]
    pub url: String,
    /// Its size in bytes.
    pub size: u64,
}

/// A published release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// The git tag.
    pub tag: String,
    /// The tag without its `v`.
    pub version: String,
    /// When it was published, as GitHub writes it.
    pub published_at: String,
    /// The notes of the release, in Markdown.
    pub changelog: String,
    /// Marked by its author as not final.
    pub prerelease: bool,
    /// The plugin archive, `InfoPanel.*.zip`.
    pub asset: Option<Asset>,
}

impl Release {
    /// The points of the notes: the lines of its lists, without the marker.
    pub fn changelog_items(&self) -> Vec<&str> {
        let lines = self.changelog.lines().map(str::trim);
        lines
            .filter_map(|line| line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")))
            .collect()
    }
}

#[derive(Deserialize)]
struct Raw {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    published_at: Option<String>,
    body: Option<String>,
    #[serde(default)]
    assets: Vec<Asset>,
}

/// Reads the answer of GitHub; drafts are not releases.
pub fn parse_releases(json: &[u8]) -> Result<Vec<Release>, CatalogError> {
    let raw: Vec<Raw> = serde_json::from_slice(json)?;
    let published = raw.into_iter().filter(|raw| !raw.draft);
    Ok(published.map(release).collect())
}

fn release(raw: Raw) -> Release {
    let is_plugin = |asset: &Asset| {
        let name = asset.name.to_ascii_lowercase();
        name.starts_with("infopanel.") && name.ends_with(".zip")
    };
    Release {
        version: without_v(&raw.tag_name).to_owned(),
        tag: raw.tag_name,
        published_at: raw.published_at.unwrap_or_default(),
        changelog: raw.body.unwrap_or_default(),
        prerelease: raw.prerelease,
        asset: raw.assets.into_iter().find(is_plugin),
    }
}

/// The newest final release that has an archive to install.
pub fn latest_release(releases: &[Release]) -> Option<&Release> {
    releases
        .iter()
        .find(|release| !release.prerelease && release.asset.is_some())
}
