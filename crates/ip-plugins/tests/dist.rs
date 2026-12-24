//! The folder `packaging/windows/build-dotnet.sh` writes, searched as the program searches
//! its own: everything here is observed on that output. Ignored by default, it needs
//! `IP_DIST`, the folder the script wrote: `tests/run_all_tests.sh ip-plugins` runs the
//! script and then these. The check in `dist_run`, which starts the host, is for Windows;
//! run under Wine it shows what Wine does, not what Windows does.

#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

#[cfg(windows)]
mod dist_run;

use std::fs;
use std::path::PathBuf;

use ip_plugins::{BUNDLED_PLUGINS, HostProgram, PluginFolders, PluginPackage, discover_plugins};
use ip_sensors::libre::HelperCommand;

/// The assemblies the host must hand to the plugins, which do not carry their own.
const SHARED: [&str; 2] = ["InfoPanel.Plugins.dll", "InfoPanel.Plugins.Graphics.dll"];

fn built(variable: &str) -> PathBuf {
    let path = std::env::var_os(variable);
    PathBuf::from(path.unwrap_or_else(|| panic!("{variable} is not set")))
}

fn dist() -> PathBuf {
    built("IP_DIST")
}

/// A data folder of this run only, where the shipped host writes.
fn data_folder() -> PathBuf {
    std::env::temp_dir().join(format!("ip-host-data-{}", std::process::id()))
}

fn host() -> HostProgram {
    HostProgram::beside(&dist(), data_folder()).unwrap()
}

fn bundled() -> Vec<PluginPackage> {
    let dist = dist();
    let found = discover_plugins(&PluginFolders::beside(&dist, dist.join("no-added-plugins")));
    assert!(found.problems.is_empty(), "{:?}", found.problems);
    found.packages
}

#[test]
#[ignore = "needs the output of packaging/windows/build-dotnet.sh in IP_DIST"]
fn the_program_finds_the_host_the_helper_and_the_bundled_plugins() {
    assert!(host().program().is_file());
    assert!(HelperCommand::beside(&dist()).program().is_file());
    let packages = bundled();
    let names: Vec<_> = packages.iter().map(|p| p.folder_name.as_str()).collect();
    assert_eq!(names, BUNDLED_PLUGINS);
    for package in packages {
        assert!(package.dll_path.is_file(), "{}", package.folder_name);
        assert!(package.info.is_some(), "{}", package.folder_name);
        // Without it the .NET loader does not find the libraries of the plugin.
        let deps = format!("{}.deps.json", package.folder_name);
        assert!(package.folder.join(deps).is_file());
        // A copy of its own would make the plugin's `IPlugin` another type than the host's.
        for shared in SHARED {
            assert!(!package.folder.join(shared).exists(), "{shared}");
        }
    }
}

#[test]
#[ignore = "needs the output of packaging/windows/build-dotnet.sh in IP_DIST"]
fn the_host_brings_the_runtime_and_the_frameworks_of_the_original_app() {
    let host = host();
    let folder = host.program().parent().unwrap();
    let files = [
        "coreclr.dll",
        "hostfxr.dll",
        "PresentationFramework.dll",
        "System.Windows.Forms.dll",
        "Microsoft.AspNetCore.dll",
        "Microsoft.Windows.SDK.NET.dll",
        "libSkiaSharp.dll",
    ];
    for file in files.into_iter().chain(SHARED) {
        assert!(folder.join(file).is_file(), "{file}");
    }
    let config = folder.join("InfoPanel.Plugins.Host.runtimeconfig.json");
    let config = fs::read_to_string(config).unwrap();
    // "includedFrameworks" is how a self-contained program says it needs nothing installed.
    for text in [
        "includedFrameworks",
        "Microsoft.WindowsDesktop.App",
        "Microsoft.AspNetCore.App",
    ] {
        assert!(config.contains(text), "{text} not in {config}");
    }
}
