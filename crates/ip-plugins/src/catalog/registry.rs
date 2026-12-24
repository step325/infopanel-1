//! `plugins.json` (`PLUGIN-REGISTRY.md`).

use serde::Deserialize;

use super::CatalogError;

/// The category of a plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// Players and audio.
    Media,
    /// Performance and hardware.
    Monitoring,
    /// Tools.
    Utilities,
    /// Anything else, and anything unknown.
    Other,
}

/// One plugin of the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryEntry {
    /// `owner/name` on GitHub.
    pub repo: String,
    /// Name shown.
    pub name: String,
    /// What it does.
    pub description: String,
    /// Its category.
    pub category: Category,
    /// Oldest InfoPanel it runs on; the original never checks it, and neither do we.
    pub min_version: Option<String>,
    /// Address of its icon.
    pub icon: Option<String>,
}

impl RegistryEntry {
    /// The name of the repository, which is the folder the plugin installs as.
    pub fn repo_name(&self) -> &str {
        self.repo.split_once('/').map_or("", |(_, name)| name)
    }

    /// The name the catalogue of the original gives it, which its `.hub` files hold: the
    /// repository in lower case with `-` between owner and name.
    pub fn original_slug(&self) -> String {
        self.repo.replace('/', "-").to_ascii_lowercase()
    }

    /// Whether the text of a `.hub` file means this plugin.
    pub(super) fn is_marked_by(&self, hub: &str) -> bool {
        let names = [&self.repo, self.repo_name(), &self.original_slug()];
        names.iter().any(|name| hub.eq_ignore_ascii_case(name))
    }

    /// The owner of the repository.
    pub fn author(&self) -> &str {
        self.repo.split_once('/').map_or("", |(owner, _)| owner)
    }
}

#[derive(Deserialize)]
struct File {
    plugins: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw {
    repo: String,
    name: Option<String>,
    description: Option<String>,
    category: Option<String>,
    min_version: Option<String>,
    icon: Option<String>,
}

/// The plugins of the registry, in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registry {
    entries: Vec<RegistryEntry>,
}

impl Registry {
    /// Reads the file. An entry without a usable repository is left out on its own.
    pub fn parse(json: &[u8]) -> Result<Self, CatalogError> {
        let file: File = serde_json::from_slice(json)?;
        let raw = file.plugins.into_iter();
        let entries = raw
            .filter_map(|value| serde_json::from_value::<Raw>(value).ok())
            .filter(|raw| is_repository(&raw.repo))
            .map(entry)
            .collect();
        Ok(Self { entries })
    }

    /// Every plugin.
    pub fn entries(&self) -> &[RegistryEntry] {
        &self.entries
    }

    /// The plugins whose name, description or repository hold `text`, whatever the case,
    /// of one category or of all, sorted by name.
    pub fn search(&self, text: &str, category: Option<Category>) -> Vec<&RegistryEntry> {
        let text = text.trim().to_lowercase();
        let holds = |field: &str| field.to_lowercase().contains(&text);
        let mut found: Vec<_> = self
            .entries
            .iter()
            .filter(|e| category.is_none_or(|wanted| e.category == wanted))
            .filter(|e| holds(&e.name) || holds(&e.description) || holds(&e.repo))
            .collect();
        found.sort_by_key(|e| e.name.to_lowercase());
        found
    }
}

fn entry(raw: Raw) -> RegistryEntry {
    let category = match raw.category.as_deref() {
        Some("media") => Category::Media,
        Some("monitoring") => Category::Monitoring,
        Some("utilities") => Category::Utilities,
        _ => Category::Other,
    };
    let repo_name = raw.repo.split_once('/').map_or("", |(_, name)| name);
    RegistryEntry {
        name: raw.name.unwrap_or_else(|| repo_name.to_owned()),
        description: raw.description.unwrap_or_default(),
        category,
        min_version: raw.min_version,
        icon: raw.icon,
        repo: raw.repo,
    }
}

/// `owner/name` with the characters of GitHub only: it becomes part of an address.
fn is_repository(repo: &str) -> bool {
    let part = |part: &str| {
        let allowed = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
        !part.is_empty() && part != "." && part != ".." && part.chars().all(allowed)
    };
    repo.split_once('/')
        .is_some_and(|(owner, name)| part(owner) && part(name))
}
