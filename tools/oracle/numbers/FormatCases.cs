using System.Globalization;

namespace Oracle;

/// double.ToString(format, culture) tables.
internal static class FormatCases
{
    private static readonly string[] Formats =
    [
        "0", "0.0", "0.00", "0.000", "0.#", "0.##", "0.0#", "00.00",
        "F0", "F1", "F2", "F3", "F", "f2", "F20", "N0", "N1", "N2", "N3", "N8", "N16", "N", "n1",
    ];

    private static readonly string[] Names =
        ["", "en-US", "it-IT", "de-DE", "fr-FR", "hi-IN", "sv-SE"];

    private static CultureInfo Culture(string name) =>
        name.Length == 0 ? CultureInfo.InvariantCulture : new CultureInfo(name, false);

    public static IEnumerable<string[]> Cultures()
    {
        foreach (var name in Names)
        {
            var info = Culture(name).NumberFormat;
            yield return
            [
                name,
                info.NumberDecimalSeparator,
                info.NumberGroupSeparator,
                string.Join(',', info.NumberGroupSizes),
                info.NegativeSign,
                info.NumberDecimalDigits.ToString(CultureInfo.InvariantCulture),
                info.NaNSymbol,
                info.PositiveInfinitySymbol,
                info.NegativeInfinitySymbol,
                info.NumberNegativePattern.ToString(CultureInfo.InvariantCulture),
            ];
        }
    }

    /// First row: the formats. Edges run in every culture (the very long ones only in the
    /// invariant one, to keep the file small), random values in the invariant one.
    public static IEnumerable<string[]> Format(int count)
    {
        yield return ["#", "#", .. Formats];
        foreach (var name in Names)
        {
            foreach (var value in Values.Edges.Where(v => name.Length == 0 || IsShort(v)))
            {
                yield return Row(name, value);
            }
        }

        foreach (var value in Values.Random(count))
        {
            yield return Row("", value);
        }
    }

    private static bool IsShort(double value) =>
        !double.IsFinite(value) || Math.Abs(value) < 1e18;

    private static string[] Row(string name, double value) =>
        [name, Tsv.Bits(value), .. Formats.Select(f => value.ToString(f, Culture(name)))];
}
