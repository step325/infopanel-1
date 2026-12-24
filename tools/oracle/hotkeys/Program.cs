// Writes the tables the tests of ip-platform read: the virtual key code WPF gives each
// member of its Key enum, and what the original code does with hotkey modifiers and with
// the profiles bound to a program.
#nullable enable
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;

namespace InfoPanel.Oracle
{
    /// <summary>A copy of the WPF enum for the copied code; checked against the real one.</summary>
    [Flags]
    public enum ModifierKeys { None = 0, Alt = 1, Control = 2, Shift = 4, Windows = 8 }

    /// <summary>What the copied code reads of a profile.</summary>
    public class Profile
    {
        public string Name = "";
        public bool Active;
        public string? TriggerProcessNames;
    }

    public static partial class Copied
    {
        private const string Header = "# Written by tools/oracle/hotkeys: do not edit.";

        private static readonly (string Name, bool Active, string? Triggers)[] Profiles =
        {
            ("always", true, null),
            ("blank", true, "  "),
            ("chrome", true, "chrome"),
            ("game", true, " Cyberpunk2077.EXE , witcher3 "),
            ("off", false, "chrome"),
            ("off-always", false, null),
            ("empties", true, ",, ,"),
            ("dotted", true, "my.app,tool.exe.exe"),
            ("accent", true, "Éditeur,straße,ıstanbul"),
            ("spaces", true, "\tnote pad\u00a0,two words.exe"),
            ("exe-alone", true, ".exe"),
        };

        private static readonly string?[] Foregrounds =
        {
            null, "", "   ", "chrome", "CHROME", "chrome.exe", " chrome ", "cyberpunk2077",
            "Witcher3.Exe", "firefox", "my.app", "my", "tool.exe", "tool", "éditeur", "STRASSE",
            "STRAẞE", "STRAßE", "Istanbul", "ISTANBUL", "note pad", "two words", "exe",
        };

        private static readonly string[] Paths =
        {
            "C:/Program Files/Google/Chrome/chrome.exe", "C:/x/My.App.exe", "C:/x/noext", "C:/x/.hidden",
            "C:/x/trailing.", "chrome.exe", "C:/dir.v2/tool", "C:/x/a.b.c",
        };

        private static readonly string[] Running =
        {
            "svchost", "Chrome", "chrome", "explorer", "Éditeur", "éditeur", "_hidden", "Zed",
            "alpha", "[x]", "  ", "", "SVCHOST", "a b",
        };

        private static string Cell(string? text) =>
            text is null ? "\\N" : text.Replace("\t", "\\t").Replace("\u00a0", "\\a");

        public static void Main(string[] args)
        {
            var folder = args[0];
            using var wpf = new RealWpf();
            File.WriteAllLines(Path.Combine(folder, "hotkeys.tsv"), HotkeyRows(wpf));
            File.WriteAllLines(Path.Combine(folder, "foreground.tsv"), ForegroundRows());
        }

        private static IEnumerable<string> HotkeyRows(RealWpf wpf)
        {
            foreach (var (name, value) in wpf.Members("System.Windows.Input.ModifierKeys"))
                if (value != (int)Enum.Parse<ModifierKeys>(name))
                    throw new InvalidOperationException($"{name} differs from WPF");

            var convert = wpf.VirtualKeyFromKey();
            yield return Header;
            foreach (var (name, value) in wpf.Members("System.Windows.Input.Key"))
                yield return $"key\t{name}\t{value}\t{convert(value)}";
            for (var flags = 0; flags < 16; flags++)
                yield return $"modifiers\t{(ModifierKeys)flags}\t{ToWin32Modifiers((ModifierKeys)flags)}";
            yield return $"norepeat\t{MOD_NOREPEAT}";
        }

        private static IEnumerable<string> ForegroundRows()
        {
            yield return Header;
            var profiles = Profiles
                .Select(p => new Profile { Name = p.Name, Active = p.Active, TriggerProcessNames = p.Triggers })
                .ToList();
            foreach (var p in profiles)
                yield return $"profile\t{p.Name}\t{(p.Active ? 1 : 0)}\t{Cell(p.TriggerProcessNames)}";
            foreach (var foreground in Foregrounds)
                foreach (var hideOthers in new[] { true, false })
                {
                    var matching = GetMatchingTriggerProfiles(profiles, foreground);
                    var shown = Shown(profiles, matching, hideOthers).Select(p => p.Name);
                    yield return $"shown\t{Cell(foreground)}\t{(hideOthers ? 1 : 0)}\t{string.Join(",", shown)}";
                }
            foreach (var file in Paths)
                yield return $"process\t{file}\t{Path.GetFileNameWithoutExtension(file)}";
            // ProcessPickerControl.xaml.cs: unique without case, ordered without case.
            var names = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            foreach (var name in Running)
                if (!string.IsNullOrWhiteSpace(name)) names.Add(name);
            foreach (var name in Running) yield return $"running\t{Cell(name)}";
            foreach (var name in names.OrderBy(n => n, StringComparer.OrdinalIgnoreCase))
                yield return $"picker\t{name}";
        }
    }
}
