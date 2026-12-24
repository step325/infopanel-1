using System.Globalization;

namespace Oracle;

/// The Thai Buddhist, Persian and Um al-Qura calendars, which some cultures use by default.
internal static class Calendars
{
    /// The years whose Persian new year the Rust crate has in its table.
    private const int FirstYear = 1800;
    private const int LastYear = 2300;

    private static readonly (int Year, int Month, int Day)[] Days =
    [
        (1800, 4, 1), (2024, 3, 19), (2024, 3, 20), (2025, 3, 20), (2025, 3, 21),
        (2026, 3, 20), (2026, 3, 21), (2026, 4, 14), (2026, 9, 22), (2026, 9, 23),
        (2026, 12, 24), (2027, 1, 1), (2300, 12, 31),
    ];

    /// Days inside the range of UmAlQuraCalendar, which throws outside it.
    private static readonly (int Year, int Month, int Day)[] UmAlQuraDays =
    [
        (1900, 4, 30), (1900, 5, 29), (2026, 2, 17), (2026, 2, 18), (2026, 3, 19),
        (2026, 6, 15), (2026, 6, 16), (2026, 12, 24), (2027, 1, 1), (2077, 11, 16),
    ];

    /// "U" is left out: .NET loads the Gregorian names of the culture for it.
    private static readonly string[] Formats =
    [
        "d", "D", "f", "F", "g", "G", "m", "y", "t", "T", "r", "o", "s", "u",
        "dd/MM/yyyy", "yyyy-MM-dd", "M/d/yy", "dddd, MMMM d, yyyy", "MMM yyyy", "ddMMMM",
        "%y", "yy", "yyy", "yyyy", "yyyyy", "%M", "%d", "MMMM", "dddd", "yyyy g",
    ];

    public static IEnumerable<string[]> Rows() => Table(Days, umAlQura: false);

    public static IEnumerable<string[]> UmAlQuraRows() => Table(UmAlQuraDays, umAlQura: true);

    private static IEnumerable<string[]> Table(
        (int Year, int Month, int Day)[] days, bool umAlQura) => Tables.Rows(
        days.Select(d => new Moment("UTC", d.Year, d.Month, d.Day, 15, 7, 9, 0)).ToArray(),
        Formats,
        Cultures.OtherCalendars
            .Where(n => Cultures.Get(n).DateTimeFormat.Calendar is UmAlQuraCalendar == umAlQura)
            .ToArray());

    /// Rows of (Gregorian year, day of March of the new year, last day of the year before).
    public static IEnumerable<string[]> PersianNewYears()
    {
        var calendar = new PersianCalendar();
        for (var year = FirstYear; year <= LastYear; year++)
        {
            var first = Enumerable.Range(15, 12)
                .Select(day => new DateTime(year, 3, day))
                .Single(t => calendar.GetMonth(t) == 1 && calendar.GetDayOfMonth(t) == 1);
            yield return
                [Text(year), Text(first.Day), Text(calendar.GetDayOfMonth(first.AddDays(-1)))];
        }
    }

    private static string Text(int value) => value.ToString(CultureInfo.InvariantCulture);
}
