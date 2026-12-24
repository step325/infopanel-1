using System.Globalization;
using System.Text;

// Every text is written with what is not printable ASCII as \uXXXX, so that spaces that
// do not break are told apart from the others.
static string Plain(string text)
{
    var written = new StringBuilder();
    foreach (var c in text)
        written.Append(c is >= ' ' and <= '~' ? c.ToString() : $"\\u{(int)c:X4}");
    return written.ToString();
}

static void Say(string key, string value) => Console.WriteLine($"  {key}={Plain(value)}");

static void Print(string title, CultureInfo culture)
{
    var n = culture.NumberFormat;
    var d = culture.DateTimeFormat;
    Console.WriteLine($"{title} {culture.Name}");
    Say("decimal", n.NumberDecimalSeparator);
    Say("group", n.NumberGroupSeparator);
    Say("sizes", string.Join(';', n.NumberGroupSizes));
    Say("negative", n.NegativeSign);
    Say("digits", n.NumberDecimalDigits.ToString(CultureInfo.InvariantCulture));
    Say("am", d.AMDesignator);
    Say("pm", d.PMDesignator);
    Say("dateSeparator", d.DateSeparator);
    Say("timeSeparator", d.TimeSeparator);
    Say("shortDate", d.ShortDatePattern);
    Say("longDate", d.LongDatePattern);
    Say("shortTime", d.ShortTimePattern);
    Say("longTime", d.LongTimePattern);
    Say("monthDay", d.MonthDayPattern);
    Say("yearMonth", d.YearMonthPattern);
    Say("calendar", d.Calendar.GetType().Name);
    Say("days", string.Join(',', d.DayNames));
    Say("months", string.Join(',', d.MonthNames));
    Say("genitiveMonths", string.Join(',', d.MonthGenitiveNames));
    Say("shortMonths", string.Join(',', d.AbbreviatedMonthNames));
    Say("shortGenitiveMonths", string.Join(',', d.AbbreviatedMonthGenitiveNames));
    Say("era", d.GetEraName(d.Calendar.GetEra(new DateTime(2026, 12, 24))));
    Say("date", new DateTime(2026, 12, 24).ToString("d MMMM yyyy g | MMMM yyyy | d MMM", culture));
}

// The version of the collation tells ICU from NLS: NLS has no version 153.
Console.WriteLine($"sort={CultureInfo.InvariantCulture.CompareInfo.Version.FullVersion:X}");
Print("user", CultureInfo.CurrentCulture);
Print("plain", CultureInfo.GetCultureInfo(CultureInfo.CurrentCulture.Name));
