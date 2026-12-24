//! Files of InfoPanel on disk: where they are, atomic writes with the previous version
//! kept, and reading that never takes a damaged file for an absent one.
//!
//! The folder of the C# program is never written.

mod archive;
mod aside;
mod assets;
mod atomic;
mod error;
mod export;
mod first_run;
mod guid;
mod import;
mod layout;
mod load;
mod locate;
mod migrate;
mod name;
mod prune;
mod rebind;
mod store;
mod trash;
mod unused;
mod upgrade;
mod upkeep;

pub use error::StoreError;
pub use export::is_profile_archive;
pub use first_run::{FirstRun, first_run, resolved};
pub use guid::new_guid;
pub use import::{ImportLimits, Imported};
pub use layout::DataDir;
pub use load::{Damage, Loaded, Peeked};
pub use locate::{Folders, Platform};
pub use migrate::{CURRENT_VERSION, fresh_settings, migrate_settings};
pub use prune::{Prune, PruneSkip};
pub use rebind::{HwInfoKey, HwInfoSensors, rebind_hwinfo};
pub use store::Store;
pub use trash::PruneReport;
pub use upgrade::Upgrade;
