using System.Globalization;

namespace Oracle;

/// The cultures of the tables: the five the Rust crate ships as constants, plus an
/// artificial one whose parts all differ, so that every substitution is visible.
internal static class Cultures
{
    public const string Artificial = "x-test";

    public static string[] Names { get; private set; } =
        ["", "en-US", "it-IT", "de-DE", "fr-FR", Artificial];

    /// Cultures whose own calendar is not the Gregorian one.
    public static string[] OtherCalendars { get; private set; } = ["th-TH", "fa-IR", "ar-SA"];

    /// Replaces the lists with every culture of the machine: a wider check of the rules,
    /// too large to commit.
    public static void UseEveryCulture()
    {
        var all = CultureInfo.GetCultures(CultureTypes.SpecificCultures)
            .ToLookup(c => c.DateTimeFormat.Calendar is GregorianCalendar, c => c.Name);
        Names = [.. all[true], Artificial];
        OtherCalendars = [.. all[false]];
    }

    public static CultureInfo Get(string name)
    {
        if (name == Artificial)
        {
            return Build();
        }

        return name.Length == 0 ? CultureInfo.InvariantCulture : new CultureInfo(name, false);
    }

    private static CultureInfo Build()
    {
        var culture = (CultureInfo)CultureInfo.InvariantCulture.Clone();
        var info = culture.DateTimeFormat;
        info.DayNames = Numbered("Day", 7);
        info.AbbreviatedDayNames = Numbered("D", 7);
        info.MonthNames = [.. Numbered("Month", 12), ""];
        info.MonthGenitiveNames = [.. Numbered("OfMonth", 12), ""];
        info.AbbreviatedMonthNames = [.. Numbered("M", 12), ""];
        info.AbbreviatedMonthGenitiveNames = [.. Numbered("oM", 12), ""];
        info.AMDesignator = "";
        info.PMDesignator = "xy";
        info.DateSeparator = "--";
        info.TimeSeparator = "..";
        info.ShortDatePattern = "d/M/yy";
        info.LongDatePattern = "dddd d MMMM yyyy";
        info.ShortTimePattern = "H:mm";
        info.LongTimePattern = "h:mm:ss t";
        info.FullDateTimePattern = "MMMM yyyy, HH:mm";
        info.MonthDayPattern = "MMMM, d";
        info.YearMonthPattern = "yyyy/MMM";
        return culture;
    }

    private static string[] Numbered(string prefix, int count) =>
        Enumerable.Range(1, count).Select(i => prefix + i).ToArray();

    /// Rows of (culture, field, values...).
    public static IEnumerable<string[]> Rows()
    {
        foreach (var name in Names.Concat(OtherCalendars))
        {
            var info = Get(name).DateTimeFormat;
            yield return [name, "calendar", info.Calendar.GetType().Name];
            yield return [name, "day_names", .. info.DayNames];
            yield return [name, "abbreviated_day_names", .. info.AbbreviatedDayNames];
            yield return [name, "month_names", .. info.MonthNames.Take(12)];
            yield return [name, "month_genitive_names", .. info.MonthGenitiveNames.Take(12)];
            yield return [name, "abbreviated_month_names", .. info.AbbreviatedMonthNames.Take(12)];
            yield return
                [name, "abbreviated_month_genitive_names", .. info.AbbreviatedMonthGenitiveNames.Take(12)];
            yield return [name, "am_designator", info.AMDesignator];
            yield return [name, "pm_designator", info.PMDesignator];
            yield return [name, "era_name", info.GetEraName(1)];
            yield return [name, "date_separator", info.DateSeparator];
            yield return [name, "time_separator", info.TimeSeparator];
            yield return [name, "short_date_pattern", info.ShortDatePattern];
            yield return [name, "long_date_pattern", info.LongDatePattern];
            yield return [name, "short_time_pattern", info.ShortTimePattern];
            yield return [name, "long_time_pattern", info.LongTimePattern];
            yield return [name, "full_date_time_pattern", info.FullDateTimePattern];
            yield return [name, "month_day_pattern", info.MonthDayPattern];
            yield return [name, "year_month_pattern", info.YearMonthPattern];
        }
    }
}
