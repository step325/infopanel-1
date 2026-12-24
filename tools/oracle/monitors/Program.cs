// Writes the table the tests of ip-platform read: the monitors of a few PCs and what the
// original code does with them.
#nullable enable
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using SkiaSharp;

namespace InfoPanel.Oracle
{
    /// <summary>What the copied code reads of a profile.</summary>
    public class Profile
    {
        public TargetWindow? TargetWindow;
        public bool StrictWindowMatching;
        public int WindowX;
        public int WindowY;
    }

    /// <summary>In the place of System.Windows.Point.</summary>
    public record struct Point(double X, double Y);

    internal static class Program
    {
        private static MonitorInfo Screen(int n, int x, int y, int w, int h, bool primary = false) =>
            new() { DeviceName = $@"\\.\DISPLAY{n}", Bounds = SKRect.Create(x, y, w, h), IsPrimary = primary };

        private static readonly (string, MonitorInfo[], string[])[] Layouts =
        {
            ("one", new[] { Screen(1, 0, 0, 1920, 1080, true) }, new[] { "" }),
            ("primary-second", new[] { Screen(1, -2560, 0, 2560, 1440), Screen(2, 0, 0, 1920, 1080, true) },
                new[] { "LG ULTRAGEAR", "" }),
            ("three", new[] { Screen(2, 0, 0, 1920, 1080, true), Screen(10, 1920, -200, 1920, 1080),
                Screen(1, -801, 300, 801, 481) }, new[] { "DELL U2415", "Beada", "" }),
            ("mirrored", new[] { Screen(1, 0, 0, 1920, 1080), Screen(2, 0, 0, 1920, 1080, true) }, new[] { "", "" }),
            ("none", Array.Empty<MonitorInfo>(), Array.Empty<string>()),
        };

        private static readonly string?[] Names =
        {
            "none", null, @"\\.\DISPLAY1", @"\\.\DISPLAY2", @"\\.\display2", @"\\.\DISPLAY10", @"\\.\DISPLAY7",
        };

        private static readonly (int, int)[] Sizes =
        {
            (1920, 1080), (2560, 1440), (801, 481), (1024, 600),
        };

        private static readonly (int, int)[] Points =
        {
            (0, 0), (10, 20), (-1, 0), (1919, 1079), (1920, 0), (1920, -200), (-801, 300), (-802, 300),
            (-400, 781), (5000, 5000), (-5000, -5000), (960, -100), (960, 3000),
        };

        public static void Main(string[] args)
        {
            var rows = new List<string> { "# Written by tools/oracle/monitors: do not edit." };
            foreach (var (layout, monitors, friendly) in Layouts)
            {
                for (var i = 0; i < monitors.Length; i++)
                    rows.Add(Monitor(layout, monitors[i], friendly[i]));
                Choices(rows, layout, monitors.ToList());
                Under(rows, layout, monitors.ToList());
                Labels(rows, layout, monitors, friendly);
                Current(rows, layout, monitors);
            }
            Friendly(rows);
            File.WriteAllText(args[0], string.Join('\n', rows) + "\n");
            Console.WriteLine($"{rows.Count} rows");
        }

        private static string Monitor(string layout, MonitorInfo m, string friendly) =>
            string.Join('\t', "monitor", layout, m.DeviceName, friendly, (int)m.Bounds.Left, (int)m.Bounds.Top,
                (int)m.Bounds.Width, (int)m.Bounds.Height, m.IsPrimary ? 1 : 0);

        private static void Choices(List<string> rows, string layout, List<MonitorInfo> monitors)
        {
            foreach (var name in Names)
                foreach (var (w, h) in Sizes)
                    foreach (var strict in new[] { false, true })
                    {
                        var target = name == "none" ? null : new TargetWindow(0, 0, w, h, name);
                        var profile = new Profile { TargetWindow = target, StrictWindowMatching = strict, WindowX = 30, WindowY = -7 };
                        var (found, x, y) = Copied.Choose(profile, monitors);
                        var index = found == null ? -1 : monitors.IndexOf(found);
                        rows.Add(string.Join('\t', "choose", layout, name ?? "null", w, h, strict ? 1 : 0, index, x, y));
                    }
        }

        private static void Under(List<string> rows, string layout, List<MonitorInfo> monitors)
        {
            foreach (var (px, py) in Points)
            {
                var point = new SKPoint(px, py);
                var found = Copied.GetWindowScreen(point, monitors);
                if (found == null)
                {
                    rows.Add(string.Join('\t', "at", layout, px, py, -1, 0, 0));
                    continue;
                }
                var relative = Copied.GetWindowRelativePosition(found, point);
                rows.Add(string.Join('\t', "at", layout, px, py, monitors.IndexOf(found), (int)relative.X, (int)relative.Y));
            }
        }

        private static void Labels(List<string> rows, string layout, MonitorInfo[] monitors, string[] friendly)
        {
            foreach (var m in Copied.Ordered(monitors))
            {
                var option = new DisplayOption
                {
                    DeviceName = m.DeviceName ?? "",
                    FriendlyName = friendly[Array.IndexOf(monitors, m)],
                    X = (int)m.Bounds.Left,
                    Y = (int)m.Bounds.Top,
                    Width = (int)m.Bounds.Width,
                    Height = (int)m.Bounds.Height,
                    IsPrimary = m.IsPrimary,
                };
                rows.Add(string.Join('\t', "label", layout, Array.IndexOf(monitors, m), option.Label));
            }
        }

        // The entry of the picker for a saved monitor, and what choosing an entry writes.
        private static void Current(List<string> rows, string layout, MonitorInfo[] monitors)
        {
            var listed = Copied.Ordered(monitors).Select(Option).ToList();
            var picker = new Picker { Displays = listed };
            // The places a profile can have saved: each monitor, the first one moved, none.
            var places = monitors.Select(m => Option(m).ToTargetWindow())
                .Select(t => (t.X, t.Y, t.Width, t.Height))
                .Concat(monitors.Take(1).Select(m => ((int)m.Bounds.Left + 1, (int)m.Bounds.Top,
                    (int)m.Bounds.Width, (int)m.Bounds.Height)))
                .Append((0, 0, 1024, 600))
                .ToList();
            foreach (var name in Names.Append(""))
                foreach (var (x, y, w, h) in places)
                {
                    var target = name == "none" ? null : new TargetWindow(x, y, w, h, name);
                    var found = picker.FindDisplayFor(target);
                    rows.Add(string.Join('\t', "current", layout, name ?? "null", x, y, w, h, Index(monitors, found)));
                    foreach (var option in listed)
                    {
                        var before = name == "none" ? null : new TargetWindow(x, y, w, h, name);
                        var profile = new Profile { TargetWindow = before, WindowX = 30, WindowY = -7 };
                        Copied.Pick(profile, option);
                        var changed = !ReferenceEquals(before, profile.TargetWindow);
                        rows.Add(string.Join('\t', "pick", layout, name ?? "null", x, y, w, h,
                            Index(monitors, option), changed ? 1 : 0, profile.WindowX, profile.WindowY));
                    }
                }
        }

        private static DisplayOption Option(MonitorInfo m) => new()
        {
            DeviceName = m.DeviceName ?? "",
            X = (int)m.Bounds.Left,
            Y = (int)m.Bounds.Top,
            Width = (int)m.Bounds.Width,
            Height = (int)m.Bounds.Height,
            IsPrimary = m.IsPrimary,
        };

        private static int Index(MonitorInfo[] monitors, DisplayOption? option) =>
            option == null ? -1 : Array.FindIndex(monitors, m => m.DeviceName == option.DeviceName);

        private static void Friendly(List<string> rows)
        {
            var found = new (string?, string?)[]
            {
                (@"\\.\DISPLAY1", "  LG ULTRAWIDE "), (@"\\.\display1", "Second name"), (@"\\.\DISPLAY2", "   "),
                (@"\\.\DISPLAY2", "DELL"), ("", "Nameless"), (@" \\.\DISPLAY3 ", "Trimmed"), (@"\\.\DISPLAY4", null),
            };
            foreach (var (gdi, friendly) in found)
                rows.Add(string.Join('\t', "found", gdi, friendly));
            foreach (var pair in Copied.Friendly(found))
                rows.Add(string.Join('\t', "named", pair.Key, pair.Value));
        }
    }
}
