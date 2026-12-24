//! The three folders of the hosts of one user, private where they must be.

#![allow(dead_code, clippy::unwrap_used)]

use std::path::Path;

use ip_platform::{Grant, PlatformError, Security, judge_private_tree};

use crate::acl::FULL;
use crate::disk::{DIRECTORY, Fake};

pub const SHARED: &str = "/disk/ProgramData/infopanel-rs";
pub const HOSTS: &str = "/disk/ProgramData/infopanel-rs/hosts";
pub const MINE: &str = "/disk/ProgramData/infopanel-rs/hosts/S-1-5-21-1-2-3-1001";
pub const LOG: &str = "/disk/ProgramData/infopanel-rs/hosts/S-1-5-21-1-2-3-1001/a.log";
pub const ADMINISTRATORS: &str = "S-1-5-32-544";
pub const USERS: &str = "S-1-5-32-545";

pub fn private() -> Security {
    let all = |sid: &str| Grant {
        sid: sid.to_owned(),
        mask: FULL,
        inherit_only: false,
    };
    Security {
        owner: ADMINISTRATORS.to_owned(),
        grants: Some(vec![all(ADMINISTRATORS), all("S-1-5-18")]),
    }
}

pub fn made() -> Fake {
    let mut fake = Fake::installed();
    fake.folder(MINE);
    fake.file(LOG);
    for folder in [HOSTS, MINE] {
        fake.set(folder, DIRECTORY, private());
    }
    fake.set(LOG, 0x20, private());
    fake
}

pub fn judged(fake: &Fake) -> Result<(), PlatformError> {
    judge_private_tree(Path::new(MINE), fake)
}

pub fn not_private(done: &Result<(), PlatformError>, at: &str) -> bool {
    matches!(done, Err(PlatformError::NotPrivate(path)) if path == Path::new(at))
}
