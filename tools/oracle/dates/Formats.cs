using System.Text;

namespace Oracle;

internal static class Formats
{
    private const string Letters = "dMyHhmsfFtgKz:/";

    /// The formats offered by the interface and the defaults of the two elements.
    private static readonly string[] Application =
    [
        "hh:mm:ss tt", "dd/MM/yyyy", "h:mm tt", "h:mm:ss tt", "HH:mm", "HH:mm:ss", "h tt",
        "M/d/yy", "MMM d, yyyy", "MMMM d, yyyy", "dddd, MMMM d, yyyy", "yyyy-MM-dd",
        "H:mm:ss", "H:mm",
    ];

    private static readonly string[] Special =
    [
        "d MMMM", "MMMM d", "dd MMMM yyyy", "ddMMMM", "MMMMdd", "d. MMM", "MMM yyyy", "ddd, MMM",
        "dddd MMMM", "ddd MMMM dd", "d ddd MMMM", "MMMM ddd d", "'d' MMMM", "\\d MMMM",
        "MMMM 'dd'", "MMM MMM d",
        "''", "\"\"", "'abc'", "\"abc\"", "'dd MM'", "'a\\'b'", "\"a'b\"", "'a\"b'", "'a\\\\'",
        "'abc", "\"abc", "abc'", "'abc\\", "'\\'", "abc\\", "\\\\", "\\a", "\\'", "\\\"", "a\\",
        "%", "%%", "d%", "%d", "%dd", "%M", "%MMM", "%y", "%h", "%t", "%F", "%f", "%K", "%z",
        "%:", "%/", "%a", "% ", "%'", "%\"", "%\\", "%\\d", "%d%M", "d %%", "%%d", "\\%", "'%'",
        ".F", ".FFF", ".f", "ss.FFFFFFF", "ss.fffffff", "ss'.'FF", "x.%F", "..F", ".\\F",
        "HH:mm:ss.FFF", "s.F K", "'.'F", "ffffffff", "FFFFFFFF", "d ffffffff", "yyyyyyyyyyyyyyyy",
        "yyyyyyyyyyyyyyyyy", "yyyyyyyyyyyyyyyyyyyy", "abc", "xyz 123", "a.b,c-d;e", "T Z",
        "d\U0001D538", "\\\U0001D538", "%\U0001D538", "'é°'", "é°—", " ", "  ", "d ", " d",
    ];

    public static IEnumerable<string> Explicit()
    {
        yield return "";
        // Every single character is a standard format, valid or not.
        for (var c = ' '; c <= '~'; c++)
        {
            yield return c.ToString();
        }

        yield return "é";
        yield return "\U0001D538";
        foreach (var letter in Letters)
        {
            for (var length = 2; length <= 9; length++)
            {
                yield return new string(letter, length);
            }

            yield return "%" + letter;
            yield return "x" + letter;
        }

        foreach (var format in Application.Concat(Special).Distinct())
        {
            yield return format;
        }
    }

    public static readonly string[] Calendar =
    [
        "d", "D", "f", "F", "g", "G", "m", "y", "t", "T", "U", "r", "o", "s", "u",
        "dddd, d MMMM yyyy", "ddd d MMM yy", "MMMM", "MMM", "dddd", "ddd", "%M",
    ];

    /// Random formats over an alphabet made of everything that has a meaning.
    public static IEnumerable<string> Fuzz(int count)
    {
        string[] pieces =
        [
            "d", "M", "y", "H", "h", "m", "s", "f", "F", "t", "g", "K", "z", ":", "/", "'", "\"",
            "\\", "%", " ", ".", "-", "a", "X", "é", "\U0001D538", "dd", "MMM", "yyyy",
        ];
        var random = new Random(8);
        var seen = new HashSet<string>();
        while (seen.Count < count)
        {
            var text = new StringBuilder();
            for (var i = random.Next(1, 10); i > 0; i--)
            {
                text.Append(pieces[random.Next(pieces.Length)]);
            }

            if (seen.Add(text.ToString()))
            {
                yield return text.ToString();
            }
        }
    }
}
