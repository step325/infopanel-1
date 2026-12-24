using System.Globalization;

namespace Oracle;

/// String.ToUpper() and ToLower() with a culture, which the clock and the calendar apply.
internal static class Casing
{
    private static readonly string[] Names =
        ["tr-TR", "az-Latn-AZ", "az-Cyrl-AZ", "en-US", "it-IT", "el-GR", "ka-GE", "C"];

    /// Rows of (culture, character, upper, lower) as code points: every character that
    /// changes in the invariant culture, then, for each other culture, those where it
    /// differs from the invariant one.
    public static IEnumerable<string[]> Map()
    {
        var invariant = CultureInfo.InvariantCulture.TextInfo;
        foreach (var name in Names.Prepend(""))
        {
            var info = Info(name);
            for (var code = 0; code <= 0x10FFFF; code++)
            {
                if (code is >= 0xD800 and <= 0xDFFF)
                {
                    continue;
                }

                var text = char.ConvertFromUtf32(code);
                var upper = info.ToUpper(text);
                var lower = info.ToLower(text);
                var listed = name.Length == 0
                    ? upper != text || lower != text
                    : upper != invariant.ToUpper(text) || lower != invariant.ToLower(text);
                if (listed)
                {
                    yield return [name, Codes(text), Codes(upper), Codes(lower)];
                }
            }
        }
    }

    /// Rows of (culture, text, upper, lower).
    public static IEnumerable<string[]> Texts()
    {
        var date = new DateTime(2026, 4, 14);
        foreach (var name in Names.Prepend(""))
        {
            var culture = new CultureInfo(name, false);
            var format = culture.DateTimeFormat;
            string[] texts =
            [
                .. format.DayNames, .. format.AbbreviatedDayNames,
                .. format.MonthNames.Take(12), .. format.AbbreviatedMonthNames.Take(12),
                date.ToString("MMMM yyyy", culture), date.ToString("'Straße' yyyy", culture),
                "MBAR/MIN", "iıİI", "ß ŉ ǰ ΐ և ﬁ", "ᾳ ῳ ᾼ ǅ ǈ", "ΟΔΟΣ ὈΔΥΣΣΕΎΣ",
                "ქართული", "𝔸 𐐨 𐐀",
            ];
            foreach (var text in texts)
            {
                yield return [name, text, culture.TextInfo.ToUpper(text), culture.TextInfo.ToLower(text)];
            }
        }
    }

    private static TextInfo Info(string name) => new CultureInfo(name, false).TextInfo;

    private static string Codes(string text) => string.Join(
        ' ', text.EnumerateRunes().Select(r => r.Value.ToString("X", CultureInfo.InvariantCulture)));
}
