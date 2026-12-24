// Prints ticks and what the interpolation of PanelDraw.CreateVideoOverlay writes for them.
using System;
using System.IO;
using System.Text;

internal static class Program
{
    public static void Main(string[] args)
    {
        const long Ms = TimeSpan.TicksPerMillisecond;
        const long Second = TimeSpan.TicksPerSecond;
        const long Minute = TimeSpan.TicksPerMinute;
        const long Hour = TimeSpan.TicksPerHour;
        const long Day = TimeSpan.TicksPerDay;
        long[] values =
        [
            0, 1, Ms - 1, Ms, Ms + 9999, 999 * Ms, Second - 1, Second, 59 * Second + 999 * Ms,
            Minute, 61 * Minute + 5 * Second + 7 * Ms, Hour, 23 * Hour + 59 * Minute + 59 * Second + 999 * Ms,
            Day, Day + Ms, 25 * Hour + 2 * Minute + 3 * Second + 40 * Ms, 100 * Day + 5 * Hour,
            12345678901L, long.MaxValue,
        ];
        var text = new StringBuilder("# ticks of 100 ns, then {t:hh\\:mm\\:ss\\.fff}. Written by tools/oracle/timespan.\n");
        foreach (var ticks in values)
        {
            var currentTime = new TimeSpan(ticks);
            // As in PanelDraw.cs.
            var timeDisplay = $"{currentTime:hh\\:mm\\:ss\\.fff}";
            text.Append(ticks).Append('\t').Append(timeDisplay).Append('\n');
        }
        File.WriteAllText(args[0], text.ToString());
    }
}
