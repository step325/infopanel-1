//! Where `ffmpeg` is looked for once the environment is rebuilt: `ip-video` also looks
//! in `PATH`, which then holds folders of Windows alone. Run under Wine. The program
//! itself gives the renderer its own folder alone (`drawing/renderer.rs`): this holds
//! for whatever else would search as `ip-video` does.
//!
//! The rebuilding changes the whole process: it is done in a child of the test.

#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use ip_platform::harden_environment;
use ip_video::search_dirs;

const PLANTED: &str = r"C:\users\planted";
const CHILD: &str = "IP_APP_SEARCH_CHILD";
const HERE: &str = "ffmpeg_is_looked_for_beside_the_program_and_in_windows_alone";

fn searched() -> Vec<PathBuf> {
    let program = env::current_exe().unwrap();
    search_dirs(Some(&program), env::var_os("PATH").as_deref())
}

fn lower(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

#[test]
fn ffmpeg_is_looked_for_beside_the_program_and_in_windows_alone() {
    if env::var_os(CHILD).is_none() {
        let child = Command::new(env::current_exe().unwrap())
            .args(["--exact", HERE])
            .env("PATH", PLANTED)
            .env(CHILD, "1")
            .status()
            .unwrap();
        assert!(child.success());
        return;
    }
    assert!(searched().contains(&PathBuf::from(PLANTED)));
    harden_environment().unwrap();
    let found = searched();
    let beside = env::current_exe().unwrap().parent().unwrap().to_path_buf();
    assert_eq!(found[0], beside);
    let windows = lower(Path::new(&env::var_os("SystemRoot").unwrap()));
    assert_eq!(found.len(), 4, "{found:?}");
    for folder in &found[1..] {
        assert!(lower(folder).starts_with(&windows), "{found:?}");
    }
}
