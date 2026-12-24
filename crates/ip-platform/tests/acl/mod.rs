//! Permission lists as Windows gives them, on paths that Linux can split too: `/`
//! stands for the root of the disk.

#![allow(dead_code)]

use std::path::Path;

use ip_platform::{Grant, Security};

pub const PROGRAM: &str = "/disk/Program Files/infopanel-rs/infopanel-rs.exe";
pub const FOLDER: &str = "/disk/Program Files/infopanel-rs";
pub const ABOVE: &str = "/disk/Program Files";

const ADMINISTRATORS: &str = "S-1-5-32-544";
const SYSTEM: &str = "S-1-5-18";
const INSTALLER: &str = "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464";
const USERS: &str = "S-1-5-32-545";
const CREATOR: &str = "S-1-3-0";
pub const USER: &str = "S-1-5-21-1-2-3-1001";
pub const EVERYONE: &str = "S-1-1-0";
pub const AUTHENTICATED: &str = "S-1-5-11";

/// `FILE_ALL_ACCESS`.
pub const FULL: u32 = 0x1f_01ff;
/// What "modify" grants.
pub const MODIFY: u32 = 0x13_01bf;
/// Read and execute.
const READ: u32 = 0x12_00a9;
const WRITE_DATA: u32 = 0x2;
pub const ADD_FOLDER: u32 = 0x4;
const WRITE_EA: u32 = 0x10;
const DELETE_CHILD: u32 = 0x40;
const WRITE_ATTRIBUTES: u32 = 0x100;
const DELETE: u32 = 0x1_0000;
const WRITE_DAC: u32 = 0x4_0000;
const WRITE_OWNER: u32 = 0x8_0000;
const GENERIC_ALL: u32 = 0x1000_0000;
const GENERIC_WRITE: u32 = 0x4000_0000;

pub const FORBIDDEN_PROGRAM: [u32; 9] = [
    WRITE_DATA,
    ADD_FOLDER,
    WRITE_EA,
    // With it alone a file gets a reparse point, an empty folder becomes a junction.
    WRITE_ATTRIBUTES,
    DELETE,
    WRITE_DAC,
    WRITE_OWNER,
    GENERIC_WRITE,
    GENERIC_ALL,
];
pub const ALLOWED_PROGRAM: [u32; 1] = [READ];
pub const FORBIDDEN_FOLDER: [u32; 9] = [
    WRITE_DATA,
    ADD_FOLDER,
    DELETE_CHILD,
    WRITE_ATTRIBUTES,
    DELETE,
    WRITE_DAC,
    WRITE_OWNER,
    GENERIC_WRITE,
    GENERIC_ALL,
];
pub const ALLOWED_FOLDER: [u32; 1] = [READ];
pub const FORBIDDEN_ABOVE: [u32; 5] = [DELETE_CHILD, DELETE, WRITE_DAC, WRITE_OWNER, GENERIC_ALL];
// The folders above are never empty, so their attributes do not make them a junction.
pub const ALLOWED_ABOVE: [u32; 5] = [
    READ,
    WRITE_DATA,
    ADD_FOLDER,
    WRITE_ATTRIBUTES,
    GENERIC_WRITE,
];
pub const FORBIDDEN_ROOT: [u32; 4] = [DELETE_CHILD, WRITE_DAC, WRITE_OWNER, GENERIC_ALL];
pub const ALLOWED_ROOT: [u32; 4] = [READ, ADD_FOLDER, DELETE, GENERIC_WRITE];

fn grant(sid: &str, mask: u32, inherit_only: bool) -> Grant {
    Grant {
        sid: sid.to_owned(),
        mask,
        inherit_only,
    }
}

/// What a folder or a file under `Program Files` usually has.
pub fn usual(_path: &Path) -> Security {
    Security {
        owner: INSTALLER.to_owned(),
        grants: Some(vec![
            grant(INSTALLER, FULL, false),
            grant(SYSTEM, FULL, false),
            grant(ADMINISTRATORS, FULL, false),
            grant(USERS, READ, false),
            grant(CREATOR, GENERIC_ALL, true),
        ]),
    }
}

pub fn granting(mut security: Security, sid: &str, mask: u32, inherit_only: bool) -> Security {
    let added = grant(sid, mask, inherit_only);
    security.grants.get_or_insert_default().push(added);
    security
}
