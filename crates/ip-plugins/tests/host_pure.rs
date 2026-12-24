//! The pure rules of the host processes. Deduced from the analysis (08, 3.3, 3.11, 6.2,
//! 6.5) and from the C# sources; `host_live.rs` checks the command line against the host.

#![allow(clippy::unwrap_used)]

use std::ffi::OsString;
use std::path::Path;
use std::time::Duration;

use ip_plugins::{ConfigProperty, ConfigType, ConfigValue};
use ip_plugins::{HOST_DATA_VARIABLE, HostProgram, host_settings_folder};
use ip_plugins::{RestartPolicy, Restarts, Timings, pipe_name};

fn texts(arguments: Vec<OsString>) -> Vec<String> {
    let text = |argument: OsString| argument.into_string().unwrap();
    arguments.into_iter().map(text).collect()
}

#[test]
fn the_separate_host_takes_a_pipe_and_a_dll() {
    let program = HostProgram::new("InfoPanel.Plugins.Host.exe");
    let arguments = program.arguments("InfoPanel.Plugin.1", Path::new("C:\\a b\\P\\P.dll"));
    assert_eq!(
        texts(arguments),
        [
            "--pipe",
            "InfoPanel.Plugin.1",
            "--plugin",
            "C:\\a b\\P\\P.dll"
        ]
    );
}

#[test]
fn the_installed_app_used_as_a_host_wants_its_switch_first() {
    let program = HostProgram::installed_app("InfoPanel.exe");
    let arguments = program.arguments("p", Path::new("P.dll"));
    assert_eq!(texts(arguments)[0], "--plugin-host");
}

#[test]
fn the_host_shipped_with_the_program_is_in_its_dotnet_folder() {
    // The layout `packaging/windows/build-dotnet.sh` writes; `dist.rs` checks its output.
    let program = HostProgram::beside(Path::new("app"), "data").unwrap();
    let app = std::path::absolute("app").unwrap();
    let expected = app
        .join("dotnet")
        .join("host")
        .join("InfoPanel.Plugins.Host.exe");
    assert_eq!(program.program(), expected);
    // It starts in the folder of the program, as under the original, which makes it the
    // current one (`App.xaml.cs:310-315`): a plugin may name a file from there.
    assert_eq!(program.working_folder(), Some(app.as_path()));
    let elsewhere = HostProgram::installed_app("InfoPanel.exe");
    assert_eq!(elsewhere.working_folder(), None);
    let arguments = program.arguments("name", Path::new("Extras.dll"));
    assert_eq!(
        texts(arguments),
        ["--pipe", "name", "--plugin", "Extras.dll"]
    );
}

#[test]
fn the_shipped_host_is_told_to_keep_its_files_in_our_data_folder() {
    // The sources of the original write under %LOCALAPPDATA%\InfoPanel, the folder of the
    // original program; `dotnet/InfoPanel.Plugins.Host.Rs` reads this variable instead.
    let data = std::env::current_dir().unwrap().join("data");
    let program = HostProgram::beside(Path::new("app"), &data).unwrap();
    let told: Vec<_> = program.environment().collect();
    assert_eq!(told, [(HOST_DATA_VARIABLE, data.as_os_str())]);
    // The sources still add their own two folders to the one they are given.
    let settings = data.join("InfoPanel").join("plugins");
    assert_eq!(host_settings_folder(&data), settings);
    // Another host, and the installed original, keep their own places.
    let installed = HostProgram::installed_app("InfoPanel.exe");
    assert_eq!(installed.environment().count(), 0);
}

/// The host ignores a path that is not fully qualified (`HostEnvironment.cs`).
#[test]
fn a_relative_data_folder_is_given_to_the_host_as_an_absolute_one() {
    let program = HostProgram::beside(Path::new("app"), "data").unwrap();
    let told: Vec<_> = program.environment().collect();
    let data = std::env::current_dir().unwrap().join("data");
    assert_eq!(told, [(HOST_DATA_VARIABLE, data.as_os_str())]);
    assert!(HostProgram::beside(Path::new("app"), "").is_err());
}

#[test]
fn a_pipe_name_has_the_prefix_of_the_original_and_32_random_digits() {
    let (first, second) = (pipe_name(), pipe_name());
    let digits = first.strip_prefix("InfoPanel.Plugin.").unwrap();
    assert_eq!(digits.len(), 32);
    assert!(digits.bytes().all(|byte| byte.is_ascii_hexdigit()));
    assert_ne!(first, second);
}

fn policy() -> RestartPolicy {
    RestartPolicy {
        max_restarts: 3,
        first_delay: Duration::from_secs(2),
        healthy_after: Duration::from_secs(60),
    }
}

#[test]
fn restarts_wait_longer_each_time_and_then_stop() {
    let mut restarts = Restarts::new(policy());
    let short = Duration::from_secs(1);
    let delays: Vec<_> = (0..4).map(|_| restarts.after_run(short)).collect();
    let seconds = |n| Some(Duration::from_secs(n));
    assert_eq!(delays, [seconds(2), seconds(4), seconds(8), None]);
}

#[test]
fn only_a_long_healthy_run_forgets_the_earlier_failures() {
    let mut restarts = Restarts::new(policy());
    for _ in 0..3 {
        restarts.after_run(Duration::from_secs(59)).unwrap();
    }
    let after = restarts.after_run(Duration::from_secs(61));
    assert_eq!(after, Some(Duration::from_secs(2)));
}

#[test]
fn a_plugin_slow_to_close_is_given_as_long_as_a_slow_one_to_start() {
    // The original waits for ShutdownAsync to the end, past its 5 seconds (observed,
    // tools/oracle/plugin-limits): a plugin that saves in Close() must not be cut off early.
    assert_eq!(Timings::default().shutdown, Duration::from_secs(30));
}

fn property(kind: ConfigType, min: Option<f64>, max: Option<f64>) -> ConfigProperty {
    ConfigProperty {
        kind,
        min_value: min,
        max_value: max,
        ..ConfigProperty::default()
    }
}

#[test]
fn a_whole_number_is_rounded_to_even_and_kept_inside_its_limits() {
    // PluginsViewModel.cs:323-336.
    let free = property(ConfigType::Integer, None, None);
    assert_eq!(free.number(2.5), ConfigValue::Integer(2));
    assert_eq!(free.number(3.5), ConfigValue::Integer(4));
    let limited = property(ConfigType::Integer, Some(0.5), Some(9.5));
    assert_eq!(limited.number(-4.0), ConfigValue::Integer(1));
    assert_eq!(limited.number(40.0), ConfigValue::Integer(9));
}

#[test]
fn a_decimal_number_is_kept_inside_its_limits() {
    // PluginsViewModel.cs:338-345.
    let limited = property(ConfigType::Double, Some(f64::NEG_INFINITY), Some(2.5));
    assert_eq!(limited.number(0.007), ConfigValue::Double(0.007));
    assert_eq!(limited.number(3.0), ConfigValue::Double(2.5));
}

#[test]
fn limits_the_wrong_way_round_do_not_stop_the_program() {
    // Math.Clamp of the original throws here; the upper limit wins.
    let odd = property(ConfigType::Double, Some(5.0), Some(1.0));
    assert_eq!(odd.number(3.0), ConfigValue::Double(1.0));
}
