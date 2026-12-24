//! The permission lists and the refusal to start at logon from a folder of the user,
//! under Wine. Wine makes these lists up from the permissions of Linux, so what it
//! answers says nothing of real Windows, where it is still to be observed.

#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::panic)]

mod claim;

use std::fs;

use claim::Data;
use ip_platform::{
    Autostart, Grant, PlatformError, TASK_NAME, check_protected, check_protected_tree,
    ensure_protected_folder, read_security,
};

#[test]
fn wine_gives_a_new_file_an_owner_and_a_list_where_the_system_may_do_all() {
    let data = Data::new("acl");
    let file = data.0.join("a.exe");
    fs::write(&file, "x").unwrap();
    for path in [file.as_path(), data.0.as_path()] {
        let security = read_security(path).unwrap();
        assert!(security.owner.starts_with("S-1-5-"), "{security:?}");
        let grants = security.grants.as_deref().unwrap_or_default();
        // `FILE_ALL_ACCESS` for the system.
        let all = |grant: &Grant| grant.sid == "S-1-5-18" && grant.mask == 0x1f_01ff;
        assert!(grants.iter().any(all), "{security:?}");
    }
    assert!(read_security(&data.0.join("missing")).is_err());
}

#[test]
fn a_program_others_can_change_is_not_started_at_logon() {
    let data = Data::new("unprotected");
    let file = data.0.join("infopanel-rs.exe");
    fs::write(&file, "x").unwrap();
    let name = format!("{TASK_NAME}-test-unprotected-{}", std::process::id());
    let task = Autostart::named(&name).unwrap();
    let refused = task.enable(&file, 0);
    let registered = task.is_enabled().unwrap();
    task.disable().unwrap();
    // The folder of the test is not under `Program Files`.
    assert!(
        matches!(&refused, Err(PlatformError::OutsideProgramFiles(_))),
        "{refused:?}"
    );
    assert!(!registered);
    let judged = check_protected(&file);
    assert!(
        matches!(judged, Err(PlatformError::OutsideProgramFiles(_))),
        "{judged:?}"
    );
    let missing = check_protected(&data.0.join("missing.exe"));
    assert!(matches!(missing, Err(PlatformError::UnprotectedProgram(_))));
}

/// A folder somebody else made is neither accepted nor taken over, and nothing is
/// created in it.
#[test]
fn a_shared_folder_of_others_is_refused() {
    let data = Data::new("plugins");
    let base = fs::canonicalize(&data.0).unwrap();
    let base = base.to_str().unwrap().trim_start_matches(r"\\?\");
    let own = std::path::Path::new(base).join("infopanel-rs");
    let plugins = own.join("plugins");
    for there in [false, true] {
        if there {
            fs::create_dir_all(&own).unwrap();
        }
        let refused = ensure_protected_folder(&plugins);
        assert!(
            matches!(refused, Err(PlatformError::ForeignShared { .. })),
            "{refused:?}"
        );
        assert!(own.is_dir() == there && !plugins.exists());
    }
    fs::create_dir_all(&plugins).unwrap();
    let judged = check_protected_tree(&plugins);
    assert!(
        matches!(judged, Err(PlatformError::UnprotectedPlugins(_))),
        "{judged:?}"
    );
}
