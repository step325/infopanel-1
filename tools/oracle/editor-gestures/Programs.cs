// The program-specific profiles: which windows are open after one round of the monitor.
using System;
using System.Collections.Generic;
using System.Linq;
using InfoPanel;
using InfoPanel.Models;
using InfoPanel.Services;

internal static class Programs
{
    private static readonly string[] Lists =
    {
        "A|1|;B|1|game;C|0|game;D|1|other.exe",
        "A|1|;B|1| Game.EXE , editor ;C|1|,;D|1|   ;E|0|",
        "A|1|chrome;B|1|chrome.exe;C|1|fire fox",
        "A|0|;B|1|über;C|1|straße;D|1|.exe;E|1|game.exe.exe",
        "A|1|",
    };

    private static readonly string[] Foregrounds =
    {
        null, "", "  ", "game", "GAME", "Game.exe", " game ", "editor", "other", "chrome", "Chrome.EXE",
        "fire fox", "ÜBER", "STRASSE", "straße", ".exe", "game.exe", "gam", ",",
    };

    private static List<Profile> Load(string list) => list.Split(';').Select(text =>
    {
        var parts = text.Split('|');
        return new Profile { Guid = Guid.NewGuid(), Name = parts[0], Active = parts[1] == "1", TriggerProcessNames = parts[2] };
    }).ToList();

    private static string Open(List<Profile> profiles) =>
        string.Join(",", profiles.Where(p => DisplayWindowManager.Instance.IsWindowOpen(p.Guid)).Select(p => p.Name));

    // profiles enabled hideOthers foreground => visible names
    public static IEnumerable<string> Rows()
    {
        foreach (var list in Lists)
            foreach (var foreground in Foregrounds)
                foreach (var (enabled, hide) in new[] { (true, true), (true, false), (false, true) })
                {
                    var profiles = Load(list);
                    DisplayWindowManager.Instance = new DisplayWindowManager();
                    if (enabled)
                    {
                        ForegroundAppMonitor.Apply(profiles, ForegroundAppMonitor.Matching(profiles, foreground), hide);
                    }
                    else
                    {
                        // What the settings page calls when the function is turned off.
                        ConfigModel.Instance.Profiles = profiles;
                        ForegroundAppMonitor.ReconcileVisibilityToActiveOnly();
                    }
                    yield return $"{list}\t{(enabled ? 1 : 0)}\t{(hide ? 1 : 0)}\t{foreground ?? "<none>"}\t{Open(profiles)}";
                }
    }
}
