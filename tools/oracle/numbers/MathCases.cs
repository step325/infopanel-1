using System.Globalization;

namespace Oracle;

/// Math.Round and the truncating casts, on values the JIT cannot fold.
internal static class MathCases
{
    public static IEnumerable<string[]> Rows(int count) =>
        Values.Edges.Concat(Values.Random(count)).Select(Row);

    private static string[] Row(double value) =>
    [
        Tsv.Bits(value),
        Tsv.Bits(Math.Round(value)),
        Tsv.Bits(Math.Round(value, 1)),
        Tsv.Bits(Math.Round(value, 2)),
        Tsv.Bits(Math.Round(value, 15)),
        Tsv.Bits(Math.Round(value, 0, MidpointRounding.AwayFromZero)),
        unchecked((int)value).ToString(CultureInfo.InvariantCulture),
        unchecked((long)value).ToString(CultureInfo.InvariantCulture),
        unchecked((byte)value).ToString(CultureInfo.InvariantCulture),
    ];
}
