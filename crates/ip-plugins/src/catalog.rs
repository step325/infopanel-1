//! The catalogue without an account and without `api.infopanel.net`: the public file
//! `plugins.json` lists the repositories, and their GitHub releases hold the archives.
//! Ratings and download counts of the original catalogue are not available this way.
//!
//! Only [`HttpFetch`] reaches the network, behind the trait [`Fetch`].

mod client;
mod download;
mod error;
mod fetch;
mod http;
mod registry;
mod release;
mod status;
mod version;

pub use client::{Catalog, REGISTRY_URL};
pub use download::Download;
pub use error::CatalogError;
pub use fetch::{Fetch, FetchError, Response};
pub use http::HttpFetch;
pub use registry::{Category, Registry, RegistryEntry};
pub use release::{Asset, Release, latest_release, parse_releases};
pub use status::{Status, installed_package, status_of};
pub use version::{DotNetVersion, is_update};
