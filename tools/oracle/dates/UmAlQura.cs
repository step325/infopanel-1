using System.Globalization;

namespace Oracle;

/// The Um al-Qura calendar, the default of ar-SA with the ICU that Microsoft ships.
internal static class UmAlQura
{
    /// Rows of (year, month, first day, last day, length) of every month .NET supports,
    /// with the two days written as Gregorian dates.
    public static IEnumerable<string[]> Months()
    {
        var calendar = new UmAlQuraCalendar();
        var first = calendar.MinSupportedDateTime;
        DateTime last;
        do
        {
            var year = calendar.GetYear(first);
            var month = calendar.GetMonth(first);
            var length = calendar.GetDaysInMonth(year, month);
            last = first.AddDays(length - 1);
            yield return [Text(year), Text(month), Day(first), Day(last), Text(length)];
            first = last.AddDays(1);
        }
        while (last < calendar.MaxSupportedDateTime.Date);
    }

    private static string Day(DateTime value) =>
        value.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture);

    private static string Text(int value) => value.ToString(CultureInfo.InvariantCulture);
}
