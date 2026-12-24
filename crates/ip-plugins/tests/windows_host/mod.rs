//! The checks, run one after the other.

mod child;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use ip_plugins::{
    HostEvent, HostLauncher, HostManager, HostProgram, HostSpec, HostState, Timings,
    WindowsLauncher,
};

const PATIENCE: Duration = Duration::from_secs(20);

fn launcher() -> WindowsLauncher {
    let program = HostProgram::new(std::env::current_exe().unwrap());
    WindowsLauncher::new(program).unwrap()
}

pub fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("--pipe") => return child::host(&arguments[1], &arguments[3]),
        Some("--linger") => return child::linger(Path::new(&arguments[1])),
        _ => {}
    }
    a_host_that_ends_before_connecting_fails_at_once();
    a_host_that_never_connects_is_given_up();
    a_host_starts_in_the_folder_it_is_given();
    the_manager_runs_restarts_and_stops_a_real_process();
    // Wine 11.23 never returns from a process creation made inside a job that has the
    // "kill on close" limit, which the original uses too. Only Windows can run this one.
    if std::env::var_os("WINEHOMEDIR").is_some() {
        println!("windows host: 4 checks passed, SKIPPED under Wine: the process tree");
        return;
    }
    killing_a_host_ends_what_it_started();
    println!("windows host: 5 checks passed");
}

fn launch_error(dll: &str, limit: Duration) -> std::io::Error {
    match launcher().launch(Path::new(dll), limit) {
        Ok(_) => panic!("{dll} connected"),
        Err(error) => error,
    }
}

fn a_host_that_ends_before_connecting_fails_at_once() {
    let start = Instant::now();
    let error = launch_error("leaves.dll", PATIENCE);
    assert!(error.to_string().contains("ended before"), "{error}");
    assert!(start.elapsed() < PATIENCE / 2);
}

fn a_host_that_never_connects_is_given_up() {
    let error = launch_error("silent.dll", Duration::from_millis(500));
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut, "{error}");
}

fn a_host_starts_in_the_folder_it_is_given() {
    let folder = std::env::temp_dir().join(format!("ip-cwd-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let marker = folder.join("where.txt");
    let program = HostProgram::new(std::env::current_exe().unwrap()).in_folder(&folder);
    let launcher = WindowsLauncher::new(program).unwrap();
    let dll = format!("where:{}", marker.display());
    assert!(
        launcher.launch(Path::new(&dll), PATIENCE).is_err(),
        "it leaves"
    );
    let told = std::fs::read_to_string(&marker).unwrap();
    let real = |path: &Path| std::fs::canonicalize(path).unwrap();
    assert_eq!(real(Path::new(&told)), real(&folder));
    std::fs::remove_dir_all(&folder).unwrap();
}

fn until(events: &Receiver<HostEvent>, wanted: impl Fn(&HostEvent) -> bool) {
    let end = Instant::now() + PATIENCE;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        let event = events.recv_timeout(left).unwrap();
        println!("  {event:?}");
        if wanted(&event) {
            return;
        }
    }
}

fn running(event: &HostEvent) -> bool {
    matches!(
        event,
        HostEvent::State {
            state: HostState::Running,
            ..
        }
    )
}

fn the_manager_runs_restarts_and_stops_a_real_process() {
    let mut timings = Timings::default();
    timings.restart.first_delay = Duration::from_millis(100);
    let (manager, events) = HostManager::new(Arc::new(launcher()), timings);
    // A path with a space: the command line is composed by the standard library.
    let spec = HostSpec::new(PathBuf::from(r"C:\a folder\serve.dll"), "serve");
    manager.add(spec, true).unwrap();
    until(&events, running);
    manager.invoke_action("serve", "test", "Hello").unwrap();
    assert!(manager.usage("serve").unwrap().memory_bytes.unwrap() > 0);
    // The host leaves in the middle of the call.
    assert!(manager.invoke_action("serve", "test", "Crash").is_err());
    until(&events, running);
    manager.invoke_action("serve", "test", "Hello").unwrap();
    let start = Instant::now();
    assert!(manager.stop_all(PATIENCE));
    assert!(
        start.elapsed() < timings.shutdown,
        "the host did not leave by itself"
    );
}

fn killing_a_host_ends_what_it_started() {
    let marker = std::env::temp_dir().join(format!("ip-linger-{}", std::process::id()));
    let _ = std::fs::remove_file(&marker);
    let dll = format!("tree:{}", marker.display());
    let mut host = launcher().launch(Path::new(&dll), PATIENCE).unwrap();
    wait_for(
        || locked(&marker) == Some(true),
        "the grandchild did not start",
    );
    host.process.kill();
    wait_for(
        || locked(&marker) == Some(false),
        "the grandchild is still alive",
    );
    let _ = std::fs::remove_file(&marker);
}

/// Whether the file is locked by another process; `None` while it does not exist.
fn locked(marker: &Path) -> Option<bool> {
    let file = std::fs::OpenOptions::new().write(true).open(marker).ok()?;
    Some(file.try_lock().is_err())
}

fn wait_for(done: impl Fn() -> bool, otherwise: &str) {
    let end = Instant::now() + PATIENCE;
    while !done() {
        assert!(Instant::now() < end, "{otherwise}");
        std::thread::sleep(Duration::from_millis(50));
    }
}
