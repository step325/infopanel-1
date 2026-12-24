using System.Globalization;

namespace Oracle;

/// Format tables: first one "@" row per moment, then (culture, format, result per moment),
/// where a result is "=" followed by the text, or "!" for a FormatException.
internal static class Tables
{
    public static IEnumerable<string[]> Rows(
        Moment[] moments, IEnumerable<string> formats, string[]? names = null)
    {
        var all = formats.ToArray();
        var cultures = (names ?? Cultures.Names).Select(n => (Name: n, Info: Cultures.Get(n))).ToArray();
        var results = new string[cultures.Length, all.Length, moments.Length];
        for (var m = 0; m < moments.Length; m++)
        {
            var (value, offset) = Enter(moments[m]);
            yield return Describe(value, offset);
            for (var c = 0; c < cultures.Length; c++)
            {
                for (var f = 0; f < all.Length; f++)
                {
                    results[c, f, m] = Apply(value, all[f], cultures[c].Info);
                }
            }
        }

        for (var c = 0; c < cultures.Length; c++)
        {
            for (var f = 0; f < all.Length; f++)
            {
                var row = new List<string> { cultures[c].Name, all[f] };
                row.AddRange(Enumerable.Range(0, moments.Length).Select(m => results[c, f, m]));
                yield return row.ToArray();
            }
        }
    }

    /// Makes the zone of the moment the local one, as it is for DateTime.Now.
    private static (DateTime, TimeSpan) Enter(Moment moment)
    {
        Environment.SetEnvironmentVariable("TZ", moment.Zone);
        TimeZoneInfo.ClearCachedData();
        var value = new DateTime(
            moment.Year, moment.Month, moment.Day, moment.Hour, moment.Minute, moment.Second,
            DateTimeKind.Local).AddTicks(moment.Ticks);
        return (value, TimeZoneInfo.Local.GetUtcOffset(value));
    }

    private static string[] Describe(DateTime value, TimeSpan offset) =>
    [
        "@",
        .. new long[]
        {
            value.Year, value.Month, value.Day, value.Hour, value.Minute, value.Second,
            value.Ticks % TimeSpan.TicksPerSecond, (int)value.DayOfWeek, (long)offset.TotalMinutes,
        }.Select(n => n.ToString(CultureInfo.InvariantCulture)),
    ];

    private static string Apply(DateTime value, string format, CultureInfo culture)
    {
        try
        {
            return "=" + value.ToString(format, culture);
        }
        catch (FormatException)
        {
            return "!";
        }
    }
}
