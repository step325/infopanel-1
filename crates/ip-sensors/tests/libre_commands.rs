//! What the program writes to the helper, the unit table and the restart policy.

#![allow(clippy::unwrap_used)]

use std::time::Duration;

use ip_sensors::libre::{Backoff, Command, LibreSettings, RestartPolicy, unit_for};

/// Observed: the C# `Protocol.Parse` of the helper reads these exact lines as meant.
#[test]
fn command_lines_are_the_ones_the_helper_was_checked_with() {
    let oracle: Vec<_> = include_str!("data/libre_commands.tsv")
        .lines()
        .map(|row| row.split('\t').next().unwrap())
        .collect();

    let commands = [
        LibreSettings::default().start_command(),
        Command::Storage { on: false },
        Command::Stop,
    ];
    let lines: Vec<String> = commands.iter().map(Command::to_line).collect();

    assert_eq!(lines, oracle);
}

/// Deduced from C#: `Math.Max(1, interval / 2)` with an integer division.
#[test]
fn the_smart_interval_becomes_update_cycles() {
    for (seconds, cycles) in [
        (30, 15),
        (31, 15),
        (3, 1),
        (1, 1),
        (0, 1),
        (-9, 1),
        (300, 150),
    ] {
        let settings = LibreSettings {
            storage: false,
            storage_interval: seconds,
        };
        let expected = Command::Start {
            proto: 1,
            storage: false,
            smart_cycles: cycles,
            interval_ms: 2000,
        };
        assert_eq!(settings.start_command(), expected, "{seconds} s");
    }
}

/// Observed: `ISensorExtensions.GetUnit` over every `SensorType` of the library.
#[test]
fn units_are_those_of_csharp() {
    for row in include_str!("data/libre_units.tsv").lines() {
        let (kind, unit) = row.split_once('\t').unwrap();
        assert_eq!(unit_for(kind), unit, "{kind}");
    }
    assert_eq!(unit_for("Unheard of"), "");
}

#[test]
fn restarts_wait_longer_each_time_and_then_stop() {
    let policy = RestartPolicy::default();
    let mut backoff = Backoff::new(policy);
    let short = Duration::from_secs(1);

    let delays: Vec<_> = (0..7)
        .map(|_| backoff.after_run(short).map(|d| d.as_secs()))
        .collect();

    let expected = [Some(2), Some(4), Some(8), Some(16), Some(32), None, None];
    assert_eq!(delays, expected);
}

#[test]
fn a_long_healthy_run_forgives_the_earlier_failures() {
    let policy = RestartPolicy::default();
    let mut backoff = Backoff::new(policy);
    for _ in 0..4 {
        backoff.after_run(Duration::ZERO);
    }

    let delay = backoff.after_run(policy.healthy_after);

    assert_eq!(delay, Some(policy.first_delay));
}

#[test]
fn a_crash_every_minute_still_ends() {
    let mut backoff = Backoff::new(RestartPolicy::default());

    let restarts = (0..100)
        .map_while(|_| backoff.after_run(Duration::from_secs(61)))
        .count();

    assert_eq!(restarts, 5);
}

#[test]
fn the_helper_shipped_with_the_program_is_in_its_dotnet_folder() {
    // The layout `packaging/windows/build-dotnet.sh` writes; ip-plugins' `dist.rs` checks
    // its output.
    let command = ip_sensors::libre::HelperCommand::beside(std::path::Path::new("app"));
    let expected = std::path::Path::new("app")
        .join("dotnet")
        .join("sensors")
        .join("InfoPanel.Sensors.Libre.exe");
    assert_eq!(command.program(), expected);
}
