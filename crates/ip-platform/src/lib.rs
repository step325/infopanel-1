//! What InfoPanel asks of the system it runs on: the monitors and the choice of that of
//! a profile, the folders, one instance at a time, privileges, the state of the process,
//! the notification icon, the hotkeys, the start with Windows, the program in front, the
//! events of power and session, opening with the associated program, ending the programs
//! it starts together with it; and what keeps an
//! elevated program from running what others chose: its environment and its folders.
//!
//! The rules are plain code, tried on Linux. Only the `cfg(windows)` modules call the
//! system, with `unsafe`. The Linux side does the least that lets the program run; it
//! lists no monitor yet.
//!
//! Order at startup: [`harden_environment`] before anything, [`prepare_process`],
//! [`claim`], then the first run of `ip-store`,
//! which must find a data folder that nothing has written to yet. [`SystemThread`], which
//! needs a thread with a message loop and has its own, can start at any time after.

mod adapters;
mod autostart;
mod children;
mod displays;
mod environment;
mod error;
mod folders;
mod foreground;
mod host_names;
mod hotkeys;
mod instance;
#[cfg(windows)]
#[allow(unsafe_code)]
mod known;
mod linked;
mod monitor;
mod names;
mod open;
mod placement;
mod pressed;
mod privilege;
mod process;
mod protection;
mod router;
mod service;
mod startup;
mod tray;

pub use adapters::{Adapter, adapter_addresses, adapter_addresses_of};
pub use autostart::{Autostart, TASK_NAME, task_xml};
pub use children::end_children_with_the_program;
pub use displays::monitors;
pub use environment::harden_environment;
pub use error::PlatformError;
pub use folders::{AppFolders, SystemFolders};
pub use foreground::{
    POLL_INTERVAL, foreground_process, picker_names, process_name, running_processes,
};
pub use host_names::host_names;
pub use hotkeys::{
    Hotkey, HotkeyAction, HotkeyPlan, STOPWATCH_PLUGIN_ID, SkipReason, Skipped, StopwatchAction,
    SwitchError, hotkey_plan, modifier_bits, switch_profile, virtual_key,
};
pub use instance::{
    ANSWER_WAIT, Answer, Claim, Instance, claim, claim_within, forget_process, instance_name,
    record_process,
};
pub use linked::has_other_names;
pub use monitor::{Monitor, Rect};
pub use names::{apply_friendly_names, from_wide, picker_order};
pub use open::{ADDRESSES, OpenRefusal, OpenTarget, RELEASES_PAGE, judge_target, open_in_system};
pub use placement::{
    Placement, assign, choose, current_entry, fill, monitor_at, pick, place, primary, remember,
};
pub use pressed::{PressedKey, is_system_chord, pressed_of, system_chord_of};
#[cfg(windows)]
pub use pressed::{held_system_chord, pressed_from_message};
pub use privilege::is_elevated;
pub use process::same_program;
pub use protection::{
    Disk, Element, Grant, MAX_ENTRIES, Making, Security, SharedSystem, check_ours, check_protected,
    check_protected_folder, check_protected_tree, ensure_judged, ensure_private_folder,
    ensure_private_judged, ensure_protected_folder, first_unprotected, judge_folder,
    judge_private_tree, judge_program, judge_tree, local_path, read_security, settle_shared,
    settle_shared_folder,
};
pub use router::{Effect, RESUME_DELAY, Router, Signal};
pub use service::{
    Refused, SystemCommand, SystemEvent, SystemListener, SystemOptions, SystemReady, SystemThread,
    SystemWaker,
};
pub use startup::{junctions_followed, prepare_process};
pub use tray::{MENU, MenuCommand, MenuEntry, ORIGINAL_ICON, copy_wide, icon_image};
