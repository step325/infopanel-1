using System;
using System.Globalization;
using System.Linq;

namespace Oracle;

/// `double.TryParse(text, NumberStyles.Any, CultureInfo.InvariantCulture)`, the call of
/// the thousands separator in `SensorDisplayItem`.
internal static class ParseCases
{
    private static readonly string[] Chosen = ["", " ", "0", "-0", "-0.0", "0.0", "-", "+", ".", ".5", "5.", "-.5",
        "1,234", "1,2,3", ",1", "1,", "1.2,3", "1,234.50", "12,3", "1..2", "1.2.3", "(12)", "( 12 )", "(-12)",
        "-(12)", "(12", "12)", "12-", "12 -", "- 12", "+12", "--1", "-1-", "¤12", "12¤", "¤-12", "-¤12", "(¤12)",
        "¤ 12", "¤¤1", "1e3", "1E+3", "1e-3", "1e", "1e+", "e3", "1.e3", ".e3", "1e99999", "-1e99999", "1e-99999",
        "NaN", "nan", "-NaN", "+NaN", " NaN ", "Infinity", "-Infinity", "+Infinity", "infinity", "∞", "-∞",
        "\t12\n", "\v12\f\r", "12\0", "12\0\0", "\012", "12 \0", "\u00a012", "12\u00a0", "１２", "0x10", "1_000",
        "00012", "123456789012345678901234567890", "0.1000000000000000055511151231257827", "1,000,000",
        "4.9406564584124654e-324", "2.2250738585072011e-308", "1.7976931348623159e308", "12 34", "(1.5e2)",
        "1.5)", "()", "(.)", "¤", "-¤", "1-)", "( -1)", "Infinity ", "(NaN)", "(Infinity)"];

    public static void Write(string path)
    {
        var tsv = new Tsv("input\tok\tvalue");
        var alphabet = "000111222559.,,+-()eE ¤\t";
        var random = new Random(11);
        var made = Enumerable.Range(0, 3000).Select(_ => new string(Enumerable.Range(0, random.Next(1, 9))
            .Select(_ => alphabet[random.Next(alphabet.Length)]).ToArray()));
        foreach (var input in Chosen.Concat(made))
        {
            var ok = double.TryParse(input, NumberStyles.Any, CultureInfo.InvariantCulture, out var value);
            tsv.Row(input, ok, ok ? Tsv.Number(value) : "");
        }
        tsv.Save(path);
    }
}
