//! Files of InfoPanel on disk: where they are, atomic writes with the previous version
//! kept, and reading that never takes a damaged file for an absent one.
//!
//! The folder of the C# program is never written.
//!
//! A program that runs as administrator uses [`DataDir::strict`]: nothing is then written,
//! moved or removed through a link. Who writes in the data folder beside this crate asks
//! [`DataDir::prepare_write`] before writing and [`DataDir::check_no_link`] before
//! removing.

mod archive;
mod aside;
mod assets;
mod atomic;
mod autosave;
mod error;
mod export;
mod first_copy;
mod first_run;
mod first_settings;
mod guard;
mod guarded;
mod guid;
mod import;
mod layout;
mod load;
mod locate;
mod media;
mod migrate;
mod name;
mod prune;
mod rebind;
mod store;
mod tail;
mod trash;
mod unused;
mod upgrade;
mod upkeep;

pub use error::StoreError;
pub use export::is_profile_archive;
pub use first_run::{FirstRun, first_run, resolved};
pub use guarded::followable;
pub use guid::new_guid;
pub use import::{ImportLimits, Imported};
pub use layout::{DataDir, leads_to};
pub use load::{Damage, Loaded, Peeked};
pub use locate::{Folders, Platform};
pub use media::MEDIA_EXTENSIONS;
pub use migrate::{CURRENT_VERSION, fresh_settings, migrate_settings};
pub use prune::{Prune, PruneSkip};
pub use rebind::{HwInfoIds, HwInfoSensors, rebind_hwinfo};
pub use store::Store;
pub use tail::Tail;
pub use trash::PruneReport;
pub use upgrade::Upgrade;
