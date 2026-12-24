using InfoPanel.Models;

namespace Oracle;

/// `ClockDisplayItem` and `CalendarDisplayItem`, format setter included.
internal static class DateCases
{
    public static void Write(string path)
    {
        var tsv = new Tsv("kind\tculture\tformat\tuppercase\tout");
        var formats = new[] { "hh:mm:ss tt", "dd/MM/yyyy", "h:mm tt", "HH:mm", "h tt", "M/d/yy", "MMM d, yyyy",
            "dddd, MMMM d, yyyy", "yyyy-MM-dd", "d MMMM HH:mm:ss.fff", "%d", "'ore' HH", "q", "'open", "", "\\" };
        // Thursday 24 December 2026, 15:04:09.123.
        InfoPanel.Models.DateTime.Current = new System.DateTime(2026, 12, 24, 15, 4, 9, 123);
        foreach (var culture in new[] { "invariant", "en-US", "it-IT" })
            foreach (var format in formats)
                foreach (var uppercase in new[] { false, true })
                {
                    Tsv.Culture(culture);
                    var clock = new ClockDisplayItem { Uppercase = uppercase };
                    clock.Format = format;
                    var calendar = new CalendarDisplayItem { Uppercase = uppercase };
                    // The calendar setter has no `try`: the original refuses the whole file.
                    try { calendar.Format = format; } catch (System.FormatException) { }
                    tsv.Row("clock", culture, format, uppercase, clock.EvaluateText());
                    tsv.Row("calendar", culture, format, uppercase, calendar.EvaluateText());
                }
        tsv.Save(path);
    }
}
